use serde::{Deserialize, Serialize};

use crate::orderbook::OpenOrder;

#[derive(Serialize, Deserialize, Debug)]
pub struct CreateOrderResponse {
    pub order_id: String,
    pub filled_quantity: f64,
    pub remaining_quantity: f64,
    pub average_price: f64
}

#[derive(Serialize, Deserialize)]
pub struct DeleteOrderResponse{
    pub filled_qty: u32,
    pub average_price: u32,
    pub success: bool,
    pub remaining_quantity: f64
}

#[derive(Serialize, Deserialize)]
pub struct Depth{
    pub bids: Vec<(u32, u32)>,
    pub asks: Vec<(u32, u32)>,
    pub lastUpdated: String
}

#[derive(Serialize)]
pub struct MatchOrders {
    pub trades: Vec<OpenOrder>,
}
