use actix_web::{web, HttpResponse, Responder};
use crate::schema::application::Application;
use crate::lmdb::application::DBApplication;

#[utoipa::path(
    post,
    path = "/api/applications",
    request_body = Application,
    responses(
        (status = 201, description = "Application created successfully"),
        (status = 400, description = "Invalid input"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn create_application(
    db: web::Data<dyn DBApplication>,
    app: web::Json<Application>,
) -> impl Responder {
    match db.save(&app.into_inner()) {
        Ok(_) => HttpResponse::Created().finish(),
        Err(e) => {
            log::error!("Failed to create application: {}", e);
            HttpResponse::InternalServerError().json("Failed to create application")
        }
    }
}

#[utoipa::path(
    get,
    path = "/api/applications/{id}",
    params(
        ("id" = String, Path, description = "Application ID")
    ),
    responses(
        (status = 200, description = "Application found", body = Application),
        (status = 404, description = "Application not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_application(
    db: web::Data<dyn DBApplication>,
    path: web::Path<String>,
) -> impl Responder {
    match db.get(&path.into_inner()) {
        Ok(Some(app)) => HttpResponse::Ok().json(app),
        Ok(None) => HttpResponse::NotFound().json("Application not found"),
        Err(e) => {
            log::error!("Failed to get application: {}", e);
            HttpResponse::InternalServerError().json("Failed to get application")
        }
    }
}

#[utoipa::path(
    put,
    path = "/api/applications/{id}",
    params(
        ("id" = String, Path, description = "Application ID")
    ),
    request_body = Application,
    responses(
        (status = 200, description = "Application updated successfully"),
        (status = 404, description = "Application not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn update_application(
    db: web::Data<dyn DBApplication>,
    path: web::Path<String>,
    app: web::Json<Application>,
) -> impl Responder {
    let mut app = app.into_inner();
    app.id = path.into_inner();
    
    match db.save(&app) {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => {
            log::error!("Failed to update application: {}", e);
            HttpResponse::InternalServerError().json("Failed to update application")
        }
    }
}

#[utoipa::path(
    delete,
    path = "/api/applications/{id}",
    params(
        ("id" = String, Path, description = "Application ID")
    ),
    responses(
        (status = 204, description = "Application deleted successfully"),
        (status = 404, description = "Application not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn delete_application(
    db: web::Data<dyn DBApplication>,
    path: web::Path<String>,
) -> impl Responder {
    match db.delete(&path.into_inner()) {
        Ok(_) => HttpResponse::NoContent().finish(),
        Err(e) => {
            log::error!("Failed to delete application: {}", e);
            HttpResponse::InternalServerError().json("Failed to delete application")
        }
    }
}

#[utoipa::path(
    get,
    path = "/api/applications",
    responses(
        (status = 200, description = "List of applications", body = [Application]),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn list_applications(
    db: web::Data<dyn DBApplication>
) -> impl Responder {
    match db.list() {
        Ok(apps) => HttpResponse::Ok().json(apps),
        Err(e) => {
            log::error!("Failed to list applications: {}", e);
            HttpResponse::InternalServerError().json("Failed to list applications")
        }
    }
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            .service(
                web::resource("/applications")
                    .route(web::post().to(create_application))
                    .route(web::get().to(list_applications))
            )
            .service(
                web::resource("/applications/{id}")
                    .route(web::get().to(get_application))
                    .route(web::put().to(update_application))
                    .route(web::delete().to(delete_application))
            )
    );
}