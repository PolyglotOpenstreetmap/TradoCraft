//! Database guards of the 2026-12-09 QA pass: references stay inside one company, a reversal
//! undoes exactly its move, the group tree has no loops, a company keeps its default language.

mod common;

use common::setup;
use sqlx::PgPool;
use uuid::Uuid;

const C2: &str = "00000000-0000-7000-8000-0000000000c2";

async fn one(db: &PgPool, sql: &'static str) -> Uuid {
    sqlx::query_scalar(sql).fetch_one(db).await.unwrap()
}

/// The demo company, a second company and a user and a product to hang rows on.
async fn world(db: &PgPool) -> (Uuid, Uuid, Uuid, Uuid) {
    let _app = setup(db.clone()).await;
    let c1 = one(db, "SELECT id FROM core.companies WHERE id <> $$00000000-0000-7000-8000-0000000000c2$$ LIMIT 1").await;
    sqlx::query("INSERT INTO core.companies (id, name, default_language) VALUES ($1::uuid, 'Second BV', 'nl')")
        .bind(C2)
        .execute(db)
        .await
        .unwrap();
    let user = one(db, "SELECT id FROM core.users LIMIT 1").await;
    let product = one(db, "SELECT id FROM products.products LIMIT 1").await;
    (c1, C2.parse().unwrap(), user, product)
}

fn violation(r: Result<sqlx::postgres::PgQueryResult, sqlx::Error>, code: &str) {
    let e = r.expect_err("the database should refuse this");
    let db = e.as_database_error().expect("a database error");
    assert_eq!(db.code().as_deref(), Some(code), "{db}");
}

#[allow(clippy::too_many_arguments)]
async fn post(
    db: &PgPool,
    product: Uuid,
    user: Uuid,
    id: Uuid,
    company: Uuid,
    qty: i32,
    from: Uuid,
    to: Uuid,
    rev: Option<Uuid>,
) -> Result<sqlx::postgres::PgQueryResult, sqlx::Error> {
    sqlx::query(
        "INSERT INTO inventory.stock_moves (id, company_id, product_id, quantity, from_location_id,
             to_location_id, kind, reason, reversed_of, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, 'transfer', 'test', $7, $8)",
    )
    .bind(id)
    .bind(company)
    .bind(product)
    .bind(qty)
    .bind(from)
    .bind(to)
    .bind(rev)
    .bind(user)
    .execute(db)
    .await
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn the_default_language_must_be_configured(db: PgPool) {
    let (c1, _, _, _) = world(&db).await;
    // 'pt' is not configured: refused at commit.
    violation(
        sqlx::query("UPDATE core.companies SET default_language = 'pt' WHERE id = $1")
            .bind(c1)
            .execute(&db)
            .await,
        "23514",
    );
    // The current default cannot be removed from the list.
    violation(
        sqlx::query("DELETE FROM core.company_languages WHERE company_id = $1 AND language = 'nl'")
            .bind(c1)
            .execute(&db)
            .await,
        "23514",
    );
    // Replacing the list and the default in one transaction is fine.
    let mut tx = db.begin().await.unwrap();
    sqlx::query("DELETE FROM core.company_languages WHERE company_id = $1")
        .bind(c1)
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query("INSERT INTO core.company_languages (company_id, language, sort_order) VALUES ($1, 'pt', 0)")
        .bind(c1)
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query("UPDATE core.companies SET default_language = 'pt' WHERE id = $1")
        .bind(c1)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn price_zones_and_suppliers_belong_to_one_company(db: PgPool) {
    let (c1, c2, _, product) = world(&db).await;
    let zone = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO pricing.price_zones (id, company_id, code, name) VALUES ($1, $2, 'zz', 'zz')",
    )
    .bind(zone)
    .bind(c1)
    .execute(&db)
    .await
    .unwrap();
    violation(
        sqlx::query(
            "INSERT INTO pricing.zone_prices (id, company_id, zone_id, product_id, unit_price, valid_from)
             VALUES ($1, $2, $3, $4, 1, '2027-01-01')",
        )
        .bind(Uuid::now_v7())
        .bind(c2)
        .bind(zone)
        .bind(product)
        .execute(&db)
        .await,
        "23503",
    );
    let supplier = Uuid::now_v7();
    sqlx::query("INSERT INTO purchasing.suppliers (id, company_id, name, country) VALUES ($1, $2, 'S', 'BE')")
        .bind(supplier)
        .bind(c1)
        .execute(&db)
        .await
        .unwrap();
    violation(
        sqlx::query(
            "INSERT INTO purchasing.supplier_closures (id, company_id, supplier_id, starts_on, ends_on)
             VALUES ($1, $2, $3, '2027-01-01', '2027-01-02')",
        )
        .bind(Uuid::now_v7())
        .bind(c2)
        .bind(supplier)
        .execute(&db)
        .await,
        "23503",
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn price_list_groups_cannot_loop(db: PgPool) {
    let (c1, _, _, _) = world(&db).await;
    let list = Uuid::now_v7();
    sqlx::query("INSERT INTO pricing.price_lists (id, company_id, code, name, valid_from) VALUES ($1, $2, 'l', 'l', '2027-01-01')")
        .bind(list)
        .bind(c1)
        .execute(&db)
        .await
        .unwrap();
    let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
    for id in [a, b] {
        sqlx::query("INSERT INTO pricing.price_list_groups (id, company_id, price_list_id) VALUES ($1, $2, $3)")
            .bind(id)
            .bind(c1)
            .bind(list)
            .execute(&db)
            .await
            .unwrap();
    }
    sqlx::query("UPDATE pricing.price_list_groups SET parent_id = $1 WHERE id = $2")
        .bind(a)
        .bind(b)
        .execute(&db)
        .await
        .unwrap();
    violation(
        sqlx::query("UPDATE pricing.price_list_groups SET parent_id = $1 WHERE id = $2")
            .bind(b)
            .bind(a)
            .execute(&db)
            .await,
        "23514",
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn one_insert_cannot_create_a_group_loop(db: PgPool) {
    let (c1, _, _, _) = world(&db).await;
    let list = Uuid::now_v7();
    sqlx::query("INSERT INTO pricing.price_lists (id, company_id, code, name, valid_from) VALUES ($1, $2, 'l', 'l', '2027-01-01')")
        .bind(list)
        .bind(c1)
        .execute(&db)
        .await
        .unwrap();
    let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
    let two_rows =
        "INSERT INTO pricing.price_list_groups (id, company_id, price_list_id, parent_id) \
                    VALUES ($1, $3, $4, $2), ($2, $3, $4, $1)";
    violation(
        sqlx::query(two_rows)
            .bind(a)
            .bind(b)
            .bind(c1)
            .bind(list)
            .execute(&db)
            .await,
        "23514",
    );
    // A parent inserted first in the same statement is fine.
    sqlx::query(
        "INSERT INTO pricing.price_list_groups (id, company_id, price_list_id, parent_id) \
         VALUES ($1, $3, $4, NULL), ($2, $3, $4, $1)",
    )
    .bind(a)
    .bind(b)
    .bind(c1)
    .bind(list)
    .execute(&db)
    .await
    .unwrap();
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn stock_stays_in_one_company_and_a_reversal_matches_its_move(db: PgPool) {
    let (c1, c2, user, product) = world(&db).await;
    let wh = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO inventory.warehouses (id, company_id, code, name) VALUES ($1, $2, 'W', 'W')",
    )
    .bind(wh)
    .bind(c1)
    .execute(&db)
    .await
    .unwrap();
    // A location of company 2 in a warehouse of company 1.
    violation(
        sqlx::query("INSERT INTO inventory.locations (id, company_id, warehouse_id, code) VALUES ($1, $2, $3, 'X')")
            .bind(Uuid::now_v7())
            .bind(c2)
            .bind(wh)
            .execute(&db)
            .await,
        "23503",
    );
    let (from, to, foreign) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
    for (id, company, wh, code, kind) in [
        (from, c1, Some(wh), "A", "internal"),
        (to, c1, Some(wh), "B", "internal"),
        (foreign, c2, None, "S", "supplier"),
    ] {
        sqlx::query("INSERT INTO inventory.locations (id, company_id, warehouse_id, code, kind) VALUES ($1, $2, $3, $4, $5)")
            .bind(id)
            .bind(company)
            .bind(wh)
            .bind(code)
            .bind(kind)
            .execute(&db)
            .await
            .unwrap();
    }
    // Company 1 cannot use a location of company 2.
    violation(
        post(&db, product, user, Uuid::now_v7(), c1, 1, foreign, to, None).await,
        "23503",
    );
    let m = Uuid::now_v7();
    post(&db, product, user, m, c1, 5, from, to, None)
        .await
        .unwrap();
    // Wrong quantity, wrong direction: refused. The exact reversal is accepted.
    violation(
        post(&db, product, user, Uuid::now_v7(), c1, 4, to, from, Some(m)).await,
        "23514",
    );
    violation(
        post(&db, product, user, Uuid::now_v7(), c1, 5, from, to, Some(m)).await,
        "23514",
    );
    post(&db, product, user, Uuid::now_v7(), c1, 5, to, from, Some(m))
        .await
        .unwrap();
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_reservation_consumed_in_full_may_reach_zero(db: PgPool) {
    let (c1, _, _, product) = world(&db).await;
    let wh = Uuid::now_v7();
    let loc = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO inventory.warehouses (id, company_id, code, name) VALUES ($1, $2, 'W', 'W')",
    )
    .bind(wh)
    .bind(c1)
    .execute(&db)
    .await
    .unwrap();
    sqlx::query("INSERT INTO inventory.locations (id, company_id, warehouse_id, code) VALUES ($1, $2, $3, 'A')")
        .bind(loc)
        .bind(c1)
        .bind(wh)
        .execute(&db)
        .await
        .unwrap();
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO inventory.reservations (id, company_id, reference_type, reference_id, product_id, location_id, quantity)
         VALUES ($1, $2, 'sales_order_line', $3, $4, $5, 2)",
    )
    .bind(id)
    .bind(c1)
    .bind(Uuid::now_v7())
    .bind(product)
    .bind(loc)
    .execute(&db)
    .await
    .unwrap();
    // Active rows still hold something.
    violation(
        sqlx::query("UPDATE inventory.reservations SET quantity = 0 WHERE id = $1")
            .bind(id)
            .execute(&db)
            .await,
        "23514",
    );
    sqlx::query("UPDATE inventory.reservations SET quantity = 0, consumed_quantity = 2, status = 'consumed' WHERE id = $1")
        .bind(id)
        .execute(&db)
        .await
        .unwrap();
}
