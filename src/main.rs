use actix_web::{web, App, HttpServer};
use std::sync::Arc;
use tracing::info;

mod schema;
mod routes;
mod lmdb;

use crate::lmdb::application::AppDatabase;
use crate::routes::application::config as application_config;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize logging
    env_logger::init();
    
    let db_path = "./data/lmdb";
    let db = Arc::new(
        AppDatabase::new(db_path)
            .expect("Failed to initialize database")
    );

    info!("🚀 Starting server at http://localhost:8080");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::from(db.clone()))
            .configure(application_config)
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}