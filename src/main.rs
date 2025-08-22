use actix_web::{delete, get, post, web::Json, App, HttpResponse, HttpServer, Responder, Result};
use serde::{Deserialize, Serialize};

use crate::{orderbook::OrderBook, routes::{create_order, delete_order, get_depth}};

pub mod routes;
pub mod input;
pub mod outputs;
pub mod orderbook;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Starting server at http://127.0.0.1:8080");

    let orderbook = OrderBook::new();

    HttpServer::new(move || {
        App::new()
        .app_data(orderbook)
            .service(create_order)
            .service(delete_order)
            .service(get_depth)
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}



