use serde::{Deserialize, Serialize};

#[derive(Deserialize, Debug, Clone, Copy)]
pub struct CreateOrderInput<'a>{
    pub price: f64,
    pub quantity: f64,
    pub user_id: &'a str,
    pub side: Side,
}

#[derive(Deserialize, Debug, PartialEq, Clone, Serialize, Copy)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Deserialize, Debug)]
pub struct DeleteOrder{
    pub order_id: String
}
