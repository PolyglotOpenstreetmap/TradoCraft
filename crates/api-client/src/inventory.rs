//! Inventory warehouses, stock balances, lots, moves, cycle counts, and reservations
//! (`/api/v1/inventory/...`).

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::client::Client;
use crate::error::ApiError;

/// Storage bin or van location within a [`Warehouse`] (OpenAPI schema `Location`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Location {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub code: String,
    pub name: String,
    pub active: bool,
}

/// Warehouse or technician service van with its locations (OpenAPI schema `Warehouse`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Warehouse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    /// `warehouse` | `van`
    pub kind: String,
    #[serde(default)]
    pub assigned_user_id: Option<Uuid>,
    #[serde(default)]
    pub assigned_user_name: Option<String>,
    pub active: bool,
    pub locations: Vec<Location>,
}

impl Client {
    /// Lists all warehouses and their locations (`GET /api/v1/inventory/warehouses`).
    pub async fn list_warehouses(&self) -> Result<Vec<Warehouse>, ApiError> {
        self.get_json("/api/v1/inventory/warehouses", &()).await
    }
}
