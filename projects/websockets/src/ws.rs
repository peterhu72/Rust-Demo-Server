use actix::{fut, ActorContext};
use crate::messages::{Disconnect, Connect, WsMessage, RouteMessage, SubscribeToChannel, UnsubscribeFromChannel, SubscribeToChannelBatch, UnsubscribeFromChannelBatch, FrontendMessage};
use crate::gateway::GatewayActor;
use actix::{Actor, ActorFuture, Addr, ContextFutureSpawner, Running, StreamHandler, WrapFuture};
use actix::{AsyncContext, Handler};
use actix_web_actors::ws;
use actix_web_actors::ws::Message::Text;
use std::time::{Duration, Instant};
use uuid::Uuid;
use serde_json;

const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(5);
const CLIENT_TIMEOUT: Duration = Duration::from_secs(10);

pub struct WsConn {
    workspace_id: Uuid,
    user_id: Uuid,
    gateway_addr: Addr<GatewayActor>,
    hb: Instant,
}

// RABBITMQ VERSION - COMMENTED OUT
// use lapin::{Channel, Connection, ConnectionProperties};
// use lapin::options::BasicPublishOptions;
// use lapin::BasicProperties;

// RABBITMQ VERSION - COMMENTED OUT
// pub struct WsConnWithRabbitMQ {
//     workspace_id: Uuid,
//     user_id: Uuid,
//     gateway_addr: Addr<GatewayActor>, // Keep for compatibility
//     hb: Instant,
//     
//     // RabbitMQ fields
//     rabbitmq_channel: Option<Channel>,
//     rabbitmq_connection: Option<Connection>,
// }
// 
// impl WsConnWithRabbitMQ {
//     pub async fn new_with_rabbitmq(workspace_id: Uuid, user_id: Uuid, rabbitmq_url: &str) -> Self {
//         let conn = Connection::connect(rabbitmq_url, ConnectionProperties::default()).await.unwrap();
//         let channel = conn.create_channel().await.unwrap();
//         
//         // Declare exchange for this workspace
//         channel.exchange_declare(
//             &format!("workspace_{}", workspace_id),
//             lapin::ExchangeKind::Topic,
//             lapin::options::ExchangeDeclareOptions::default(),
//             lapin::types::FieldTable::default(),
//         ).await.unwrap();
//         
//         Self {
//             workspace_id,
//             user_id,
//             gateway_addr: Addr::dummy(), // Not used in RabbitMQ version
//             hb: Instant::now(),
//             rabbitmq_channel: Some(channel),
//             rabbitmq_connection: Some(conn),
//         }
//     }
//     
//     async fn publish_message(&self, channel_name: &str, content: &str) {
//         if let Some(channel) = &self.rabbitmq_channel {
//             let message = serde_json::json!({
//                 "user_id": self.user_id,
//                 "content": content,
//                 "timestamp": chrono::Utc::now(),
//                 "workspace_id": self.workspace_id,
//             });
//             
//             let payload = serde_json::to_vec(&message).unwrap();
//             
//             channel.basic_publish(
//                 &format!("workspace_{}", self.workspace_id),
//                 channel_name, // routing key = channel name
//                 BasicPublishOptions::default(),
//                 &payload,
//                 BasicProperties::default(),
//             ).await.unwrap();
//         }
//     }
//     
//     async fn publish_subscription(&self, channel_name: &str, action: &str) {
//         if let Some(channel) = &self.rabbitmq_channel {
//             let message = serde_json::json!({
//                 "user_id": self.user_id,
//                 "action": action, // "subscribe" or "unsubscribe"
//                 "channel_name": channel_name,
//                 "workspace_id": self.workspace_id,
//             });
//             
//             let payload = serde_json::to_vec(&message).unwrap();
//             
//             channel.basic_publish(
//                 &format!("workspace_{}_subscriptions", self.workspace_id),
//                 "subscription", // routing key
//                 BasicPublishOptions::default(),
//                 &payload,
//                 BasicProperties::default(),
//             ).await.unwrap();
//         }
//     }
// }

impl WsConn {
    pub fn new(workspace_id: Uuid, user_id: Uuid, gateway_addr: Addr<GatewayActor>) -> WsConn {
        WsConn {
            workspace_id,
            user_id,
            gateway_addr,
            hb: Instant::now(),
        }
    }
}

impl Actor for WsConn {
    type Context = ws::WebsocketContext<Self>;

    fn started(&mut self, ctx: &mut Self::Context) {
        self.hb(ctx);

        let addr = ctx.address();
        self.gateway_addr.send(Connect {
            addr: addr.recipient(),
            workspace_id: self.workspace_id,
            user_id: self.user_id,
        })
        .into_actor(self)
        .then(|res, _, ctx| {
            match res {
                Ok(_res) => (),
                _ => ctx.stop()
            }
            fut::ready(())
        })
        .wait(ctx);
    }

    fn stopping(&mut self, _: &mut Self::Context) -> Running {
        self.gateway_addr.do_send(Disconnect { 
            workspace_id: self.workspace_id,
            user_id: self.user_id,
        });
        Running::Stop
    }
}

impl WsConn {
    fn hb(&self, ctx: &mut ws::WebsocketContext<Self>) {
        ctx.run_interval(HEARTBEAT_INTERVAL, |act, ctx| {
            if Instant::now().duration_since(act.hb) > CLIENT_TIMEOUT {
                println!("disconnecting due to failed heartbeat");
                act.gateway_addr.do_send(Disconnect { 
                    workspace_id: act.workspace_id, 
                    user_id: act.user_id 
                });
                ctx.stop();
                return;
            }

            ctx.ping(b"PING");
        });
    }
}

impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for WsConn {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        match msg {
            Ok(ws::Message::Ping(msg)) => {
                self.hb = Instant::now();
                ctx.pong(&msg);
            }
            Ok(ws::Message::Pong(_)) => {
                self.hb = Instant::now();
            }
            Ok(ws::Message::Binary(bin)) => ctx.binary(bin),
            Ok(ws::Message::Close(reason)) => {
                ctx.close(reason);
                ctx.stop();
            }
            Ok(ws::Message::Continuation(_)) => {
                ctx.stop();
            }
            Ok(ws::Message::Nop) => (),
            Ok(Text(s)) => {
                // Parse JSON message from frontend
                match serde_json::from_str::<FrontendMessage>(&s) {
                    Ok(frontend_msg) => {
                        match frontend_msg.message_type.as_str() {
                            "message" => {
                                if let (Some(channel_id), Some(content)) = (frontend_msg.channel_id, frontend_msg.content) {
                                    // Route message to gateway
                                    self.gateway_addr.do_send(RouteMessage {
                                        user_id: self.user_id,
                                        channel_id,
                                        content,
                                    });
                                }
                            }
                            "subscribe" => {
                                if let Some(channel_id) = frontend_msg.channel_id {
                                    self.gateway_addr.do_send(SubscribeToChannel {
                                        user_id: self.user_id,
                                        channel_id,
                                    });
                                }
                            }
                            "subscribe_batch" => {
                                if let Some(channel_ids) = frontend_msg.channel_ids {
                                    self.gateway_addr.do_send(SubscribeToChannelBatch {
                                        user_id: self.user_id,
                                        channel_ids,
                                    });
                                }
                            }
                            "unsubscribe" => {
                                if let Some(channel_id) = frontend_msg.channel_id {
                                    self.gateway_addr.do_send(UnsubscribeFromChannel {
                                        user_id: self.user_id,
                                        channel_id,
                                    });
                                }
                            }
                            "unsubscribe_batch" => {
                                if let Some(channel_ids) = frontend_msg.channel_ids {
                                    self.gateway_addr.do_send(UnsubscribeFromChannelBatch {
                                        user_id: self.user_id,
                                        channel_ids,
                                    });
                                }
                            }
                            _ => {
                                println!("Unknown message type: {}", frontend_msg.message_type);
                            }
                        }
                    }
                    Err(e) => {
                        println!("Failed to parse JSON message: {}", e);
                    }
                }
            },
            Err(e) => panic!("WebSocket protocol error: {}", e),
        }
    }
}

impl Handler<WsMessage> for WsConn {
    type Result = ();

    fn handle(&mut self, msg: WsMessage, ctx: &mut Self::Context) {
        ctx.text(msg.0);
    }
}