mod ws;
mod messages;
mod gateway;
mod channel;
mod start_connection;

use gateway::GatewayActor;
use channel::ChannelActor;
use messages::RegisterChannel;
use actix::Actor;
use start_connection::{start_connection as start_connection_route, start_default_connection as start_default_connection_route};
use uuid::Uuid;
use std::collections::HashMap;

use actix_web::{App, HttpServer};

// RABBITMQ VERSION - COMMENTED OUT
// async fn setup_rabbitmq() -> lapin::Connection {
//     let rabbitmq_url = "amqp://localhost:5672";
//     lapin::Connection::connect(rabbitmq_url, lapin::ConnectionProperties::default()).await.unwrap()
// }

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Create gateways for all 3 workspaces
    let workspace_1_id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440001").unwrap();
    let workspace_2_id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440002").unwrap();
    let workspace_3_id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440003").unwrap();

    let gateway_1 = GatewayActor::new(workspace_1_id).start();
    let gateway_2 = GatewayActor::new(workspace_2_id).start();
    let gateway_3 = GatewayActor::new(workspace_3_id).start();

    // Create channel actors for each workspace
    let channel_1_id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440001").unwrap();
    let channel_2_id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440002").unwrap();
    let channel_3_id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440003").unwrap();

    // Workspace 1 channels
    let channel_1_ws1 = ChannelActor::new(channel_1_id, gateway_1.clone()).start();
    let channel_2_ws1 = ChannelActor::new(channel_2_id, gateway_1.clone()).start();
    let channel_3_ws1 = ChannelActor::new(channel_3_id, gateway_1.clone()).start();

    // Workspace 2 channels
    let channel_1_ws2 = ChannelActor::new(channel_1_id, gateway_2.clone()).start();
    let channel_2_ws2 = ChannelActor::new(channel_2_id, gateway_2.clone()).start();
    let channel_3_ws2 = ChannelActor::new(channel_3_id, gateway_2.clone()).start();

    // Workspace 3 channels
    let channel_1_ws3 = ChannelActor::new(channel_1_id, gateway_3.clone()).start();
    let channel_2_ws3 = ChannelActor::new(channel_2_id, gateway_3.clone()).start();
    let channel_3_ws3 = ChannelActor::new(channel_3_id, gateway_3.clone()).start();

    // Register channel actors with their respective gateways
    // Workspace 1
    gateway_1.do_send(RegisterChannel {
        channel_id: channel_1_id,
        channel_actor: channel_1_ws1,
    });
    gateway_1.do_send(RegisterChannel {
        channel_id: channel_2_id,
        channel_actor: channel_2_ws1,
    });
    gateway_1.do_send(RegisterChannel {
        channel_id: channel_3_id,
        channel_actor: channel_3_ws1,
    });

    // Workspace 2
    gateway_2.do_send(RegisterChannel {
        channel_id: channel_1_id,
        channel_actor: channel_1_ws2,
    });
    gateway_2.do_send(RegisterChannel {
        channel_id: channel_2_id,
        channel_actor: channel_2_ws2,
    });
    gateway_2.do_send(RegisterChannel {
        channel_id: channel_3_id,
        channel_actor: channel_3_ws2,
    });

    // Workspace 3
    gateway_3.do_send(RegisterChannel {
        channel_id: channel_1_id,
        channel_actor: channel_1_ws3,
    });
    gateway_3.do_send(RegisterChannel {
        channel_id: channel_2_id,
        channel_actor: channel_2_ws3,
    });
    gateway_3.do_send(RegisterChannel {
        channel_id: channel_3_id,
        channel_actor: channel_3_ws3,
    });

    // Create a map of workspace IDs to gateways for routing
    let mut workspace_gateways: HashMap<Uuid, actix::Addr<GatewayActor>> = HashMap::new();
    workspace_gateways.insert(workspace_1_id, gateway_1.clone());
    workspace_gateways.insert(workspace_2_id, gateway_2.clone());
    workspace_gateways.insert(workspace_3_id, gateway_3.clone());

    HttpServer::new(move || {
        App::new()
            .service(start_connection_route)
            .service(start_default_connection_route)
            .data(workspace_gateways.clone())
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}

// RABBITMQ VERSION - COMMENTED OUT
// #[actix_web::main]
// async fn main_with_rabbitmq() -> std::io::Result<()> {
//     // CURRENT ACTOR-BASED APPROACH:
//     let workspace_1_id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440001").unwrap();
//     let gateway_1 = GatewayActor::new(workspace_1_id).start();
//     
//     // RABBITMQ VERSION - COMMENTED OUT:
//     // let rabbitmq_conn = setup_rabbitmq().await;
//     // 
//     // // Create channel actors that consume from RabbitMQ
//     // let channel_1 = ChannelActorWithRabbitMQ::new(
//     //     channel_1_id, 
//     //     workspace_1_id, 
//     //     "amqp://localhost:5672"
//     // ).await;
//     // 
//     // let channel_2 = ChannelActorWithRabbitMQ::new(
//     //     channel_2_id, 
//     //     workspace_1_id, 
//     //     "amqp://localhost:5672"
//     // ).await;
//     // 
//     // // Create WsConn actors that publish to RabbitMQ
//     // (This would require modifying the connection creation logic)
//     
//     HttpServer::new(move || {
//         App::new()
//             .service(start_connection_route)
//             .service(start_default_connection_route)
//             .data(gateway_1.clone()) // Current approach
//             // .data(rabbitmq_conn.clone()) // RabbitMQ approach
//     })
//     .bind("127.0.0.1:8080")?
//     .run()
//     .await
// }
