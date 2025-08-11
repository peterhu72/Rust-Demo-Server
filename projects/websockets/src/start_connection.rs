use crate::ws::WsConn;
use crate::gateway::GatewayActor;
use actix::Addr;
use actix_web::{get, web::Data, web::Path, web::Payload, Error, HttpResponse, HttpRequest};
use actix_web_actors::ws;
use uuid::Uuid;
use std::collections::HashMap;

#[get("/{workspace_id}")]
pub async fn start_connection(
    req: HttpRequest,
    stream: Payload,
    Path(workspace_id): Path<Uuid>,
    gateways: Data<HashMap<Uuid, Addr<GatewayActor>>>,
) -> Result<HttpResponse, Error> {
    // Find the correct gateway for this workspace
    if let Some(gateway) = gateways.get(&workspace_id) {
        // Generate a user ID for this connection
        let user_id = Uuid::new_v4();
        
        let ws = WsConn::new(
            workspace_id,
            user_id,
            gateway.clone()
        );

        let resp = ws::start(ws, &req, stream)?;
        Ok(resp)
    } else {
        // Workspace not found
        Ok(HttpResponse::NotFound().body("Workspace not found"))
    }
}

// Default connection route for workspace 1
#[get("/")]
pub async fn start_default_connection(
    req: HttpRequest,
    stream: Payload,
    gateways: Data<HashMap<Uuid, Addr<GatewayActor>>>,
) -> Result<HttpResponse, Error> {
    // Default to workspace 1
    let workspace_id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440001").unwrap();
    let user_id = Uuid::new_v4();
    
    if let Some(gateway) = gateways.get(&workspace_id) {
        let ws = WsConn::new(
            workspace_id,
            user_id,
            gateway.clone()
        );

        let resp = ws::start(ws, &req, stream)?;
        Ok(resp)
    } else {
        Ok(HttpResponse::NotFound().body("Default workspace not found"))
    }
}