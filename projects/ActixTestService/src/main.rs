mod api;
mod repository;
mod model;
mod config;

use actix_web::{HttpServer, App, web::Data, middleware::Logger, web};
use log::info;
use repository::TaskRepository;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Load configuration
    let config = config::Config::from_env();
    
    // Initialize logging
    std::env::set_var("RUST_LOG", &config.log_level);
    std::env::set_var("RUST_BACKTRACE", "1");
    env_logger::init();

    info!("Starting ActixTestService server on {}", config.bind_address());

    // Create repository instance
    let repository = Data::new(TaskRepository::new());

    HttpServer::new(move || {
        App::new()
            .wrap(Logger::default())
            .app_data(repository.clone())
            .service(api::health::health_check)
            .service(
                web::scope("/api")
                    .service(api::task::get_task)
                    .service(api::task::create_task)
            )
    })
    .bind(config.bind_address())?
    .run()
    .await
}