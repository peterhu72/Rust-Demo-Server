use actix_web::{get, HttpResponse};
use serde_json::json;
use log::info;

#[get("/health")]
pub async fn health_check() -> HttpResponse {
    info!("Health check endpoint called");
    
    HttpResponse::Ok()
        .content_type("application/json")
        .json(json!({
            "status": "healthy",
            "service": "ActixTestService",
            "version": "0.1.0"
        }))
} 