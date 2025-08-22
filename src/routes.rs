use std::vec;

use actix_web::{body, delete, get, post, web::Json, App, HttpResponse, HttpServer, Responder, Result};

use crate::{input::{CreateOrderInput, DeleteOrder}, outputs::{CreateOrderResponse, DeleteOrderResponse, Depth}};



#[post("/order")]
pub async fn create_order(body: Json<CreateOrderInput>) -> Result<impl Responder> {
    let price = body.price;
    let quantity = body.quantity;
    let user_id = body.user_id;
    let side = &body.side;
    
    println!("Received order: price={}, quantity={}, user_id={}, side={:?}", 
             price, quantity, user_id, side);

    let response = CreateOrderResponse {
        order_id: format!("order_{}", user_id),
    };
    
    Ok(HttpResponse::Ok().json(response))
}

#[delete("/delete")]
pub async fn delete_order(body: Json<DeleteOrder>) -> impl Responder {
    let order_id = body.0.order_id;
    println!("Deleting order: {}", order_id);

    HttpResponse::Ok().json(DeleteOrderResponse {
        filled_qty: 0,
        average_price: 100,
    })
}


#[get("/depth")]
pub async fn get_depth() -> impl Responder {
    HttpResponse::Ok().json(Depth{
        bids: vec![],
        asks: vec![],
        lastUpdated: String::from("ads")
    })
}