use std::collections::{BTreeMap, HashMap};
use serde::{Deserialize, Serialize};
use crate::{input::{CreateOrderInput, DeleteOrder, Side}, outputs::MatchOrders};

#[derive(Clone, Deserialize, Serialize)]
pub struct OpenOrder{
    pub price: f64,
    pub quantity: f64,
    pub side: Side,
    pub user_id: String,
    pub order_id: String,
    pub filled_quantity: f64
}

pub struct Orderbook{
    pub bids: BTreeMap<String, Vec<OpenOrder>>,
    pub asks: BTreeMap<String, Vec<OpenOrder>>,
    pub order_id_index: u64
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Depth{
    pub price: f64,
    pub quantity: f64
}

#[derive(Serialize)]
pub struct DepthResponse{
    pub bids: Vec<Depth>,
    pub asks: Vec<Depth>
}

impl Orderbook{
    pub fn default()->Self{
        Self{
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
            order_id_index: 0
        }
    }
}

impl Orderbook{
    pub fn create_order(&mut self, order: CreateOrderInput){
        let order_id = self.order_id_index.to_string();
        let order_id_clone = order_id.clone();
        self.order_id_index +=1;
        match order.side {
            Side::Buy=>{
                let open_order = OpenOrder{
                    price: order.price,
                    quantity: order.quantity,
                    side: order.side,
                    user_id: order.user_id.to_string(),
                    order_id: order_id,
                    filled_quantity: 0.0
                };
                self.bids.entry(order.price.to_string()).or_insert(Vec::new()).push(open_order);
            }
            Side::Sell=>{
                let open_order = OpenOrder{
                    price: order.price,
                    quantity: order.quantity,
                    side: order.side,
                    user_id: order.user_id.to_string(),
                    order_id: order_id,
                    filled_quantity: 0.0
                };
                self.asks.entry(order.price.to_string()).or_insert(Vec::new()).push(open_order);
            }
        }
        let open_order = OpenOrder{
                    price: order.price,
                    quantity: order.quantity,
                    side: order.side,
                    user_id: order.user_id.to_string(),
                    order_id: order_id_clone,
                    filled_quantity: 0.0
                };
        self.match_orders(open_order);
    }

    pub fn delete_order(&mut self, order: DeleteOrder){
        if let Some(price) = self.bids.iter().find_map(|(price, orders)|{
            if orders.iter().any(|o| o.order_id == order.order_id){
                Some(price.clone())
            }else{
                None
            }
        }){
            if let Some(orders) = self.bids.get_mut(&price){
                orders.retain(|o| o.order_id != order.order_id);
            }
        }

        if let Some(price) = self.asks.iter().find_map(|(price, orders)|{
            if orders.iter().any(|o| o.order_id == order.order_id){
                Some(price.clone())
            }else {
                None
            }
        }){
            if let Some(orders)= self.bids.get_mut(&price){
                orders.retain(|o| o.order_id!=order.order_id);
            }
        }
    }

    pub fn get_depth(&self)->DepthResponse{
        let mut bids = Vec::new();
        let mut asks = Vec::new();
        for(price, orders) in self.bids.iter(){
            bids.push(Depth {price: price.parse().unwrap(), quantity: orders.iter().map(|o| o.quantity).sum()});
        }
        for (price, orders) in self.asks.iter(){
            asks.push(Depth {price: price.parse().unwrap(), quantity: orders.iter().map(|o| o.quantity).sum()});
        }
        DepthResponse { bids, asks }
    }

    
}

impl Orderbook {
    pub fn match_orders(&mut self, mut incoming: OpenOrder) -> MatchOrders {
        let mut trades: Vec<OpenOrder> = Vec::new();

        match incoming.side {
            Side::Buy => {
                while incoming.quantity > 0.0 {
                    if let Some((price, orders)) = self.asks.iter_mut().next() {
                        let ask_price: f64 = price.parse().unwrap();
                        if incoming.price >= ask_price {
                            if let Some(mut best_ask) = orders.first_mut() {
                                let trade_qty = incoming.quantity.min(best_ask.quantity);

                                // Reduce quantities
                                incoming.quantity -= trade_qty;
                                best_ask.quantity -= trade_qty;

                                // Store matched trade
                                trades.push(OpenOrder {
                                    price: ask_price,
                                    quantity: trade_qty,
                                    side: Side::Sell,
                                    user_id: best_ask.user_id.clone(),
                                    order_id: best_ask.order_id.clone(),
                                    filled_quantity: trade_qty,
                                });

                                // Remove fully filled ask
                                if best_ask.quantity <= 0.0 {
                                    orders.remove(0);
                                }
                            }
                        } else {
                            break; // No match
                        }
                    } else {
                        break; // No asks
                    }
                }

                // Add leftover to bids if not filled
                if incoming.quantity > 0.0 {
                    self.bids
                        .entry(incoming.price.to_string())
                        .or_insert(Vec::new())
                        .push(incoming);
                }
            }

            Side::Sell => {
                while incoming.quantity > 0.0 {
                    if let Some((price, orders)) = self.bids.iter_mut().rev().next() {
                        let bid_price: f64 = price.parse().unwrap();
                        if bid_price >= incoming.price {
                            if let Some(mut best_bid) = orders.first_mut() {
                                let trade_qty = incoming.quantity.min(best_bid.quantity);

                                incoming.quantity -= trade_qty;
                                best_bid.quantity -= trade_qty;

                                trades.push(OpenOrder {
                                    price: bid_price,
                                    quantity: trade_qty,
                                    side: Side::Buy,
                                    user_id: best_bid.user_id.clone(),
                                    order_id: best_bid.order_id.clone(),
                                    filled_quantity: trade_qty,
                                });

                                if best_bid.quantity <= 0.0 {
                                    orders.remove(0);
                                }
                            }
                        } else {
                            break; // No match
                        }
                    } else {
                        break; // No bids
                    }
                }

                if incoming.quantity > 0.0 {
                    self.asks
                        .entry(incoming.price.to_string())
                        .or_insert(Vec::new())
                        .push(incoming);
                }
            }
        }

        MatchOrders { trades }
    }
}
