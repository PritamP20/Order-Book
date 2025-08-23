use serde::{Deserialize, Serialize};

#[derive(Deserialize, Debug)]
pub struct CreateOrderInput {
    pub price: f64,
    pub quantity: f64,
    pub user_id: String,
    pub side: Side,
}

#[derive(Deserialize, Debug, PartialEq, Clone, Serialize)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Deserialize, Debug)]
pub struct DeleteOrder{
    pub order_id: String
}
