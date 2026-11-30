use std::collections::{BTreeMap, BTreeSet};

use chrono::NaiveDate;
use leptos::prelude::*;
use tradocraft_api_client::imports::ColumnValues;
use tradocraft_api_client::price_lists::{PriceList, PriceListInput, PriceListZoneInput};
use tradocraft_api_client::price_zones::{PriceZone, PriceZoneInput};
use tradocraft_api_client::{ApiError, Client};
use uuid::Uuid;

use super::{spawn_api, Feedback, FeedbackView};
use crate::components::async_ops::set_alive;
use crate::state::AppContext;

#[derive(Clone)]
struct Proposal {
    code: String,
    name: String,
    zones: BTreeSet<String>,
    missing_zone: bool,
}

fn proposals(values: ColumnValues, fixed_zone: Option<&str>) -> Vec<Proposal> {
    let mut by_name = BTreeMap::new();
    for value in values.values {
        let name = value.value;
        let entry = by_name.entry(name.clone()).or_insert_with(|| Proposal {
            code: imported_code(&name),
            name,
            zones: BTreeSet::new(),
            missing_zone: false,
        });
        match fixed_zone.or(value.label.as_deref()) {
            Some(zone) if !zone.is_empty() => {
                entry.zones.insert(zone.to_string());
            }
            _ => entry.missing_zone = true,
        }
    }
    by_name.into_values().collect()
}

/// A reproducible, length-bounded code for the exact name (FNV-1a).
/// The name is checked before reusing a code, so a collision cannot merge two lists.
fn imported_code(name: &str) -> String {
    let hash = name.bytes().fold(0xcbf29ce484222325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    });
    format!("sf-{hash:016x}")
}

#[derive(Clone)]
struct Scan {
    proposals: Vec<Proposal>,
    zones: Vec<PriceZone>,
    lists: Vec<PriceList>,
    truncated: bool,
}

fn missing_zones(scan: &Scan) -> Vec<(String, String)> {
    let known: BTreeSet<_> = scan.zones.iter().map(|zone| zone.code.as_str()).collect();
    let mut names = BTreeMap::new();
    for proposal in &scan.proposals {
        for code in &proposal.zones {
            if !known.contains(code.as_str()) {
                names
                    .entry(code.as_str())
                    .and_modify(|name| *name = None)
                    .or_insert(Some(proposal.name.as_str()));
            }
        }
    }
    names
        .into_iter()
        .map(|(code, name)| {
            (
                code.to_string(),
                name.map(str::to_string)
                    .unwrap_or_else(|| format!("Zone {code}")),
            )
        })
        .collect()
}

async fn create_zones(client: &Client, proposals: Vec<(String, String)>) -> Result<(), ApiError> {
    let zones = client.list_price_zones().await?;
    let known: BTreeSet<_> = zones.iter().map(|zone| zone.code.as_str()).collect();
    let new: Vec<_> = proposals
        .into_iter()
        .filter(|(code, _)| !known.contains(code.as_str()))
        .collect();
    if let Some((code, _)) = new.iter().find(|(code, _)| code.chars().count() > 32) {
        return Err(invalid(format!(
            "Price zone code {code:?} is longer than 32 characters."
        )));
    }
    let mut sort_order = zones.iter().map(|zone| zone.sort_order).max().unwrap_or(-1);
    for (code, name) in new {
        sort_order = sort_order.saturating_add(1);
        let input = PriceZoneInput {
            code,
            name,
            sort_order,
            ..Default::default()
        };
        match client.create_price_zone(&input).await {
            Ok(_) => {}
            Err(error) if error.status() == Some(409) => {
                if !client
                    .list_price_zones()
                    .await?
                    .iter()
                    .any(|zone| zone.code == input.code)
                {
                    return Err(error);
                }
            }
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

fn belongs_to_scan(list: &PriceList, proposals: &[Proposal]) -> bool {
    proposals
        .iter()
        .any(|p| p.code == list.code && p.name == list.name)
}

fn compatible(list: &PriceList, proposal: &Proposal, date: NaiveDate) -> bool {
    list.name == proposal.name
        && list.valid_from == date
        && (list.zones.is_empty()
            || list
                .zones
                .iter()
                .map(|zone| zone.price_zone_code.as_str())
                .collect::<BTreeSet<_>>()
                == proposal.zones.iter().map(String::as_str).collect())
}

fn selected_date(value: Option<String>) -> Option<NaiveDate> {
    value.and_then(|value| NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d").ok())
}

fn invalid(message: impl Into<String>) -> ApiError {
    ApiError::InvalidConfig(message.into())
}

async fn create_lists(
    client: Client,
    proposals: Vec<Proposal>,
    date: NaiveDate,
    language: String,
) -> Result<Vec<PriceList>, ApiError> {
    let mut lists = client.list_price_lists().await?;
    if lists.iter().any(|list| !belongs_to_scan(list, &proposals)) {
        return Err(invalid(
            "Other price lists now exist. Reload the proposal before creating lists.",
        ));
    }
    let zones = client.list_price_zones().await?;
    let mut resolved = Vec::with_capacity(proposals.len());
    let mut codes = BTreeSet::new();
    for proposal in proposals {
        if !codes.insert(proposal.code.clone()) {
            return Err(invalid(
                "Two price-book names generate the same price-list code.",
            ));
        }
        if proposal.missing_zone {
            return Err(invalid(format!(
                "The file has rows for {} without a zone code.",
                proposal.name
            )));
        }
        if lists
            .iter()
            .any(|list| list.code == proposal.code && !compatible(list, &proposal, date))
        {
            return Err(invalid(format!(
                "An existing price list for {} has a different date or zones.",
                proposal.name
            )));
        }
        let settings = proposal
            .zones
            .iter()
            .map(|code| {
                let zone = zones
                    .iter()
                    .find(|zone| &zone.code == code)
                    .ok_or_else(|| invalid(format!("Price zone {code} does not exist.")))?;
                Ok(PriceListZoneInput {
                    price_zone_id: zone.id,
                    languages: vec![language.clone()],
                })
            })
            .collect::<Result<Vec<_>, ApiError>>()?;
        resolved.push((proposal, settings));
    }

    for (proposal, zones) in resolved {
        let list = match lists
            .iter()
            .find(|list| list.code == proposal.code)
            .cloned()
        {
            Some(list) => list,
            None => {
                let created = client
                    .create_price_list(&PriceListInput {
                        code: proposal.code.clone(),
                        name: proposal.name.clone(),
                        valid_from: date,
                        settings: Default::default(),
                    })
                    .await;
                match created {
                    Ok(list) => list,
                    Err(error) if error.status() == Some(409) => client
                        .list_price_lists()
                        .await?
                        .into_iter()
                        .find(|list| list.code == proposal.code)
                        .ok_or(error)?,
                    Err(error) => return Err(error),
                }
            }
        };
        let list = client.get_price_list(list.id).await?;
        if !compatible(&list, &proposal, date) {
            return Err(invalid(format!(
                "The price list for {} changed. Review it before retrying.",
                proposal.name
            )));
        }
        if list.zones.is_empty() {
            client
                .set_price_list_zones_if_empty(list.id, &zones)
                .await?;
        }
    }
    lists = client.list_price_lists().await?;
    Ok(lists)
}

#[component]
pub(super) fn ImportPriceBooks(
    file_id: Uuid,
    sheet: Option<String>,
    name_column: String,
    zone_column: Option<String>,
    fixed_zone: Option<String>,
    fixed_date: Signal<Option<String>>,
) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let can_read = super::super::phase2::can("price_lists.read");
    let can_write = super::super::phase2::can("price_lists.write");
    let can_create_zones = super::super::phase2::can("prices.write");
    let company_language = StoredValue::new(ctx.session.with_untracked(|session| {
        session
            .as_ref()
            .map(|session| session.me.company.default_language.clone())
            .unwrap_or_default()
    }));
    let scan = RwSignal::new(None::<Scan>);
    let scan_failed = RwSignal::new(None::<String>);
    let saving = RwSignal::new(false);
    let confirming = RwSignal::new(false);
    let confirming_zones = RwSignal::new(false);
    let loading_zones = RwSignal::new(false);
    let fb = Feedback::new();

    if can_read {
        spawn_api(
            ctx,
            move |client| async move {
                let lists = client.list_price_lists().await?;
                // Avoid scanning files for companies whose lists already come from another source.
                if lists.iter().any(|list| !list.code.starts_with("sf-")) {
                    return Ok(None);
                }
                let values = client
                    .import_file_column_values(
                        file_id,
                        sheet.as_deref(),
                        &name_column,
                        zone_column.as_deref(),
                        zone_column.is_some(),
                    )
                    .await?;
                let truncated = values.truncated;
                let proposals = proposals(values, fixed_zone.as_deref());
                if proposals.is_empty()
                    || lists.iter().any(|list| !belongs_to_scan(list, &proposals))
                {
                    return Ok(None);
                }
                let zones = client.list_price_zones().await?;
                Ok(Some(Scan {
                    proposals,
                    zones,
                    lists,
                    truncated,
                }))
            },
            move |result| match result {
                Ok(value) => {
                    set_alive(scan, value);
                }
                Err(error) => {
                    set_alive(scan_failed, Some(error.user_message()));
                }
            },
        );
    }

    let date = Memo::new(move |_| selected_date(fixed_date.get()));
    let missing =
        Memo::new(move |_| scan.with(|scan| scan.as_ref().map(missing_zones).unwrap_or_default()));
    let blocked = Memo::new(move |_| {
        scan.with(|scan| {
            scan.as_ref().is_none_or(|scan| {
                scan.truncated
                    || scan.proposals.iter().any(|proposal| proposal.missing_zone)
                    || missing.with(|zones| !zones.is_empty())
            })
        })
    });
    let all_ready = Memo::new(move |_| {
        date.get().is_some_and(|date| {
            scan.with(|scan| {
                scan.as_ref().is_some_and(|scan| {
                    scan.proposals.iter().all(|proposal| {
                        scan.lists.iter().any(|list| {
                            list.code == proposal.code
                                && !list.zones.is_empty()
                                && compatible(list, proposal, date)
                        })
                    })
                })
            })
        })
    });
    let update_zones = move |proposals: Option<Vec<(String, String)>>| {
        if loading_zones.get_untracked() || saving.get_untracked() {
            return;
        }
        loading_zones.set(true);
        confirming_zones.set(false);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                let created = match proposals {
                    Some(proposals) => create_zones(&client, proposals).await.map(|_| true),
                    None => Ok(false),
                };
                let zones = client.list_price_zones().await?;
                Ok((zones, created))
            },
            move |result| {
                if !set_alive(loading_zones, false) {
                    return;
                }
                match result {
                    Ok((zones, created)) => {
                        scan.update(|scan| {
                            if let Some(scan) = scan {
                                scan.zones = zones;
                            }
                        });
                        match created {
                            Ok(true) => {
                                fb.ok("Price zones are ready. Review price list creation or run the Zone prices check.");
                            }
                            Ok(false) => {}
                            Err(error) => {
                                fb.fail(error.user_message());
                            }
                        }
                    }
                    Err(error) => {
                        fb.fail(error.user_message());
                    }
                }
            },
        );
    };
    let execute_zones = move |_| {
        let proposals = missing.get_untracked();
        if can_create_zones && !proposals.is_empty() {
            update_zones(Some(proposals));
        }
    };
    let execute = move |_| {
        let (Some(date), Some(proposals)) = (
            date.get_untracked(),
            scan.with_untracked(|scan| scan.as_ref().map(|scan| scan.proposals.clone())),
        ) else {
            return;
        };
        let language = company_language.get_value();
        if blocked.get_untracked() || language.is_empty() || saving.get_untracked() {
            return;
        }
        saving.set(true);
        confirming.set(false);
        fb.clear();
        spawn_api(
            ctx,
            move |client| create_lists(client, proposals, date, language),
            move |result| {
                if !set_alive(saving, false) {
                    return;
                }
                match result {
                    Ok(lists) => {
                        scan.update(|scan| {
                            if let Some(scan) = scan {
                                scan.lists = lists;
                            }
                        });
                    }
                    Err(error) => {
                        fb.fail(error.user_message());
                    }
                }
            },
        );
    };

    view! {
        {move || scan_failed.get().map(|error| view! {
            <p role="status">{format!("Could not look up price lists from this file. {error}")}</p>
        })}
        <Show when=move || scan.with(Option::is_some)>
            <section class="tc-card" style="margin-bottom: var(--space-md);" aria-labelledby="import-price-books-title" data-target="admin-import-price-books">
                <h3 id="import-price-books-title">"Price lists from this file"</h3>
                <p>"Each distinct price-book name can become a price list with the zones shown below. Zone prices are imported in the next step."</p>
                <ul>
                    {move || scan.get().map(|scan| {
                        scan.proposals.into_iter().map(|proposal| {
                            let zones = proposal.zones.iter().map(|code| {
                                if scan.zones.iter().any(|zone| &zone.code == code) {
                                    code.clone()
                                } else {
                                    format!("{code} (missing)")
                                }
                            }).collect::<Vec<_>>().join(", ");
                            view! {
                                <li>
                                    <strong>{proposal.name}</strong>
                                    {if zones.is_empty() { " — No zone code".to_string() } else { format!(" — Zones {zones}") }}
                                    {proposal.missing_zone.then_some(" (some rows have no zone code)")}
                                </li>
                            }
                        }).collect_view()
                    })}
                </ul>
                <Show when=move || scan.with(|scan| scan.as_ref().is_some_and(|scan| scan.truncated))>
                    <p role="status">"Too many distinct price-book and zone values to propose every list from this file."</p>
                </Show>
                <Show when=move || blocked.get() && scan.with(|scan| scan.as_ref().is_some_and(|scan| !scan.truncated))>
                    <p role="status">"Make sure each price book has a valid price zone before creating price lists."</p>
                    <Show when=move || missing.with(|zones| !zones.is_empty())>
                        <button type="button" class="tc-btn"
                            disabled=move || loading_zones.get() || saving.get()
                            on:click=move |_| update_zones(None)>"Refresh price zones"</button>
                        <Show when=move || can_create_zones fallback=|| view! {
                            <p>"Creating price zones requires prices.write."</p>
                        }>
                            <button type="button" class="tc-btn" data-target="admin-import-review-missing-zones"
                                disabled=move || loading_zones.get() || saving.get()
                                on:click=move |_| confirming_zones.set(true)>
                                "Review missing price zones"
                            </button>
                            <Show when=move || confirming_zones.get()>
                                <div data-target="admin-import-missing-zones">
                                    <p>"Create these missing price zones using the exact codes from the file?"</p>
                                    <ul>
                                        {move || missing.get().into_iter().map(|(code, name)| view! {
                                            <li>{format!("{code} — {name}")}</li>
                                        }).collect_view()}
                                    </ul>
                                    <button type="button" class="tc-btn tc-btn-primary"
                                        data-target="admin-import-create-missing-zones" on:click=execute_zones>
                                        "Create missing price zones"
                                    </button>
                                    <button type="button" class="tc-btn" on:click=move |_| confirming_zones.set(false)>
                                        "Cancel"
                                    </button>
                                </div>
                            </Show>
                        </Show>
                    </Show>
                </Show>
                <Show when=move || all_ready.get()>
                    <p role="status">"These price lists already exist. Run the check to continue with Zone prices."</p>
                </Show>
                <Show when=move || !all_ready.get()>
                    <p>{move || match date.get() {
                        Some(date) => format!("Effective date {date}. Publication language {}.", company_language.get_value()),
                        None => "Set a fixed valid_from value to use as the price lists’ effective date.".to_string(),
                    }}</p>
                    <Show when=move || can_write fallback=|| view! {
                        <p>"Creating price lists requires price_lists.write."</p>
                    }>
                        <button type="button" class="tc-btn"
                            disabled=move || blocked.get() || date.get().is_none() || company_language.with_value(String::is_empty) || saving.get()
                            on:click=move |_| confirming.set(true)>
                            "Review creation"
                        </button>
                        <Show when=move || confirming.get()>
                            <p>"Create these price lists and assign the displayed zones? Product layout can be added separately."</p>
                            <button type="button" class="tc-btn tc-btn-primary" on:click=execute>
                                "Create price lists"
                            </button>
                            " "
                            <button type="button" class="tc-btn" on:click=move |_| confirming.set(false)>
                                "Cancel"
                            </button>
                        </Show>
                    </Show>
                </Show>
                <Show when=move || loading_zones.get()><p role="status">"Updating price zones…"</p></Show>
                <Show when=move || saving.get()><p role="status">"Creating price lists…"</p></Show>
                <FeedbackView fb prefix="import-price-books" />
            </section>
        </Show>
    }
}
