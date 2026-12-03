use rust_decimal::Decimal;
use sqlx::{FromRow, PgConnection, PgPool};
use tradocraft_core::import::{
    composite_key, key_parts, AuditEvent, CellValue, Cells, Column, ColumnKind, ExportTable,
    ImportEntity, Importable, Row, Table,
};
use tradocraft_core::{AppError, AppResult, CurrentUser, Permission};
use uuid::Uuid;

use crate::ledger::{post_move, virtual_location, NewMove, QUANTITY_SCALE};

const REASON: &str = "opening_balance";
const COLUMNS: &[Column] = &[
    Column::new("product_code", ColumnKind::Code, true),
    Column::new("warehouse_code", ColumnKind::Code, true),
    Column::new("location_code", ColumnKind::Code, true),
    Column::new("quantity", ColumnKind::Decimal, true),
];

struct OpeningBalances;

#[derive(FromRow)]
struct Stored {
    id: Uuid,
    product_code: String,
    warehouse_code: String,
    location_code: String,
    quantity: Decimal,
}

struct Change {
    product_id: Uuid,
    location_id: Uuid,
    quantity: Decimal,
}

async fn posted(conn: &mut PgConnection, company_id: Uuid) -> AppResult<Vec<Stored>> {
    Ok(sqlx::query_as(
        "SELECT m.id, p.code AS product_code, w.code AS warehouse_code,
                l.code AS location_code, m.quantity
         FROM inventory.stock_moves m
         JOIN products.products p ON p.id = m.product_id
         JOIN inventory.locations l ON l.id = m.to_location_id AND l.company_id = m.company_id
         JOIN inventory.warehouses w ON w.id = l.warehouse_id AND w.company_id = m.company_id
         WHERE m.company_id = $1 AND m.kind = 'adjustment' AND m.reason = $2
         ORDER BY p.code, w.code, l.code",
    )
    .bind(company_id)
    .bind(REASON)
    .fetch_all(conn)
    .await?)
}

impl Importable for OpeningBalances {
    type Stored = Stored;
    type Change = Change;
    type Context = ();

    const KEY: &'static str = "stock_opening_balances";
    const AUDIT_ENTITY: &'static str = "stock_move";
    const READ: Permission = Permission::InventoryRead;
    const WRITE: Permission = Permission::InventoryAdmin;
    const FILE_STEM: &'static str = Self::KEY;
    const COLUMNS: &'static [Column] = COLUMNS;
    const KEY_COLUMNS: &'static [&'static str] =
        &["product_code", "warehouse_code", "location_code"];

    async fn context(_: &mut PgConnection, _: &CurrentUser, _: &Table) -> AppResult<()> {
        Ok(())
    }

    async fn load(
        conn: &mut PgConnection,
        user: &CurrentUser,
        keys: &[String],
    ) -> AppResult<Vec<(String, Stored)>> {
        // Serialize opening-balance imports for this company before reading posted moves.
        sqlx::query(
            "SELECT pg_advisory_xact_lock(hashtextextended('inventory.opening_balances:' || $1::uuid::text, 0))",
        )
        .bind(user.company_id)
        .execute(&mut *conn)
        .await?;
        let keys: std::collections::HashSet<_> = keys.iter().map(String::as_str).collect();
        Ok(posted(conn, user.company_id)
            .await?
            .into_iter()
            .filter_map(|row| {
                let key =
                    composite_key(&[&row.product_code, &row.warehouse_code, &row.location_code]);
                keys.contains(key.as_str()).then_some((key, row))
            })
            .collect())
    }

    fn stored_id(stored: &Stored) -> Uuid {
        stored.id
    }

    async fn plan_row(
        conn: &mut PgConnection,
        user: &CurrentUser,
        _: &mut (),
        key: &str,
        current: Option<&Stored>,
        _: &Row,
        cells: &mut Cells<'_>,
    ) -> AppResult<Change> {
        let quantity = cells.decimal("quantity").value().unwrap_or_default();
        let mut change = Change {
            product_id: Uuid::nil(),
            location_id: Uuid::nil(),
            quantity,
        };
        if quantity <= Decimal::ZERO
            || quantity.round_dp(QUANTITY_SCALE) != quantity
            || quantity >= Decimal::from(100_000_000_000_000_i64)
        {
            cells.error(
                Some("quantity"),
                "Enter a positive stock quantity with up to 14 integer digits and four decimals.",
            );
        }
        if let Some(current) = current {
            if current.quantity != quantity {
                cells.error(Some("quantity"), "An opening balance has already been posted. Use a stock adjustment to correct it.");
            }
            return Ok(change);
        }

        let parts = key_parts(key, Self::KEY_COLUMNS.len())
            .ok_or_else(|| AppError::Validation("Invalid opening balance key".into()))?;
        let product: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM products.products
             WHERE code = $1 AND active AND product_type <> 'service' AND tracking = 'none'
             FOR SHARE",
        )
        .bind(&parts[0])
        .fetch_optional(&mut *conn)
        .await?;
        let location: Option<Uuid> = sqlx::query_scalar(
            "SELECT l.id FROM inventory.locations l
             JOIN inventory.warehouses w ON w.id = l.warehouse_id AND w.company_id = l.company_id
             WHERE l.company_id = $1 AND w.code = $2 AND l.code = $3
               AND w.active AND l.active AND l.kind = 'internal'
             FOR SHARE OF l, w",
        )
        .bind(user.company_id)
        .bind(&parts[1])
        .bind(&parts[2])
        .fetch_optional(&mut *conn)
        .await?;
        if product.is_none() {
            cells.error(
                Some("product_code"),
                "Use an active, untracked stock product.",
            );
        }
        if location.is_none() {
            cells.error(
                Some("location_code"),
                "Use an active internal location in an active warehouse.",
            );
        }
        if let (Some(product_id), Some(location_id)) = (product, location) {
            let balance: Option<Decimal> = sqlx::query_scalar(
                "SELECT quantity FROM inventory.stock_balances
                 WHERE company_id = $1 AND product_id = $2 AND location_id = $3 AND lot_id IS NULL",
            )
            .bind(user.company_id)
            .bind(product_id)
            .bind(location_id)
            .fetch_optional(conn)
            .await?;
            if balance.is_some_and(|quantity| !quantity.is_zero()) {
                cells.error(
                    Some("quantity"),
                    "This location already holds stock for this product.",
                );
            }
            change.product_id = product_id;
            change.location_id = location_id;
        }
        Ok(change)
    }

    fn unchanged(stored: &Stored, change: &Change) -> bool {
        stored.quantity == change.quantity
    }

    async fn create(
        conn: &mut PgConnection,
        user: &CurrentUser,
        id: Uuid,
        change: &Change,
    ) -> AppResult<()> {
        let source = virtual_location(conn, user.company_id, "adjustment").await?;
        let mut movement = NewMove::new(
            id,
            user,
            change.product_id,
            change.quantity,
            source,
            change.location_id,
            "adjustment",
            REASON,
        );
        movement.require_empty_destination = true;
        post_move(conn, &movement).await?;
        Ok(())
    }

    async fn update(_: &mut PgConnection, _: &CurrentUser, _: Uuid, _: &Change) -> AppResult<()> {
        Err(AppError::Conflict("Opening balances are immutable.".into()))
    }

    fn audit_event(id: Uuid, _: &str, change: &Change, _: bool) -> AuditEvent {
        AuditEvent {
            entity: Self::AUDIT_ENTITY,
            id,
            action: "adjusted",
            data: [
                ("reason".into(), REASON.into()),
                ("product_id".into(), change.product_id.to_string().into()),
                ("location_id".into(), change.location_id.to_string().into()),
                ("quantity".into(), change.quantity.to_string().into()),
            ]
            .into_iter()
            .collect(),
        }
    }

    async fn export(pool: &PgPool, user: &CurrentUser) -> AppResult<ExportTable> {
        let mut conn = pool.acquire().await?;
        let rows = posted(&mut conn, user.company_id)
            .await?
            .into_iter()
            .map(|row| {
                vec![
                    CellValue::Text(row.product_code),
                    CellValue::Text(row.warehouse_code),
                    CellValue::Text(row.location_code),
                    CellValue::Number(row.quantity),
                ]
            })
            .collect();
        Ok(ExportTable::fixed::<Self>(rows))
    }
}

pub fn opening_balances_import() -> ImportEntity {
    ImportEntity::of::<OpeningBalances>()
}
