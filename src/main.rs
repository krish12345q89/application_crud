use actix_web::{web, App, HttpServer};
use tracing::info;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

mod schema;
mod routes;
mod lmdb;
mod utopia;

use crate::lmdb::application::AppDatabase;
use crate::routes::application::config as application_config;
use crate::utopia::openapi::ApiDoc;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize logging
    env_logger::init();
    
    let db_path = "./data/lmdb";
    let db = AppDatabase::new(db_path)
        .expect("Failed to initialize database");

    info!("🚀 Starting server at http://localhost:8080");
    info!("📚 API documentation available at http://localhost:8080/docs");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(db.clone()))
            .configure(application_config)
            .service(
                SwaggerUi::new("/docs/{_:.*}")
                    .url("/api-docs/openapi.json", ApiDoc::openapi())
            )
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}