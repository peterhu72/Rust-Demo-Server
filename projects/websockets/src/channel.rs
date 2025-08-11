use crate::messages::{SubscribeToChannel, UnsubscribeFromChannel, NewMessage, GetChannelHistory, BroadcastMessage, FrontendResponse};
use actix::prelude::{Actor, Context, Handler, Addr};
use std::collections::HashSet;
use uuid::Uuid;

// RABBITMQ VERSION - COMMENTED OUT
// use lapin::{Channel, Connection, ConnectionProperties};
// use lapin::options::{BasicConsumeOptions, QueueDeclareOptions, QueueBindOptions};
// use lapin::types::FieldTable;

pub struct ChannelActor {
    channel_id: Uuid,
    subscribers: HashSet<Uuid>,  // user_ids subscribed to this channel
    gateway_addr: Addr<crate::gateway::GatewayActor>,
    messages: Vec<(Uuid, String, String)>,  // (user_id, content, timestamp)
}

// RABBITMQ VERSION - COMMENTED OUT
// pub struct ChannelActorWithRabbitMQ {
//     channel_id: Uuid,
//     channel_name: String,
//     workspace_id: Uuid,
//     subscribers: HashSet<Uuid>,
//     rabbitmq_channel: Channel,
//     rabbitmq_connection: Connection,
// }
// 
// impl ChannelActorWithRabbitMQ {
//     pub async fn new(channel_id: Uuid, workspace_id: Uuid, rabbitmq_url: &str) -> Self {
//         let conn = Connection::connect(rabbitmq_url, ConnectionProperties::default()).await.unwrap();
//         let channel = conn.create_channel().await.unwrap();
//         
//         // Declare queue for this channel
//         let queue_name = format!("workspace_{}_channel_{}", workspace_id, channel_id);
//         channel.queue_declare(
//             &queue_name,
//             QueueDeclareOptions::default(),
//             FieldTable::default(),
//         ).await.unwrap();
//         
//         // Bind queue to workspace exchange
//         channel.queue_bind(
//             &queue_name,
//             &format!("workspace_{}", workspace_id),
//             &format!("channel_{}", channel_id), // routing key
//             FieldTable::default(),
//         ).await.unwrap();
//         
//         // Start consuming messages
//         let consumer = channel.basic_consume(
//             &queue_name,
//             "channel_consumer",
//             BasicConsumeOptions::default(),
//             FieldTable::default(),
//         ).await.unwrap();
//         
//         // Spawn async task to handle incoming messages
//         tokio::spawn(async move {
//             for delivery in consumer {
//                 if let Ok((_channel, delivery)) = delivery {
//                     // Process the message
//                     let message: serde_json::Value = serde_json::from_slice(&delivery.data).unwrap();
//                     
//                     // Broadcast to all subscribers
//                     // (This would integrate with your WebSocket broadcasting logic)
//                     println!("Received message: {:?}", message);
//                     
//                     // Acknowledge the message
//                     delivery.ack(lapin::options::BasicAckOptions::default()).await.unwrap();
//                 }
//             }
//         });
//         
//         Self {
//             channel_id,
//             channel_name: format!("channel_{}", channel_id),
//             workspace_id,
//             subscribers: HashSet::new(),
//             rabbitmq_channel: channel,
//             rabbitmq_connection: conn,
//         }
//     }
// }

impl ChannelActor {
    pub fn new(channel_id: Uuid, gateway_addr: Addr<crate::gateway::GatewayActor>) -> ChannelActor {
        ChannelActor {
            channel_id,
            subscribers: HashSet::new(),
            gateway_addr,
            messages: Vec::new(),
        }
    }

    fn broadcast_message(&self, user_id: Uuid, content: String, _timestamp: String) {
        // Convert subscribers to Vec for BroadcastMessage
        let recipients: Vec<Uuid> = self.subscribers.iter().cloned().collect();
        
        // Send broadcast to gateway
        self.gateway_addr.do_send(BroadcastMessage {
            channel_id: self.channel_id,
            content,
            user_id,
            recipients,
        });
    }
}

impl Actor for ChannelActor {
    type Context = Context<Self>;
}

impl Handler<SubscribeToChannel> for ChannelActor {
    type Result = ();

    fn handle(&mut self, msg: SubscribeToChannel, _: &mut Context<Self>) {
        self.subscribers.insert(msg.user_id);
        println!("User {} subscribed to channel {}", msg.user_id, self.channel_id);
    }
}

impl Handler<UnsubscribeFromChannel> for ChannelActor {
    type Result = ();

    fn handle(&mut self, msg: UnsubscribeFromChannel, _: &mut Context<Self>) {
        self.subscribers.remove(&msg.user_id);
        println!("User {} unsubscribed from channel {}", msg.user_id, self.channel_id);
    }
}

impl Handler<NewMessage> for ChannelActor {
    type Result = ();

    fn handle(&mut self, msg: NewMessage, _: &mut Context<Self>) {
        // Store message in memory (in production, this would go to database)
        self.messages.push((msg.user_id, msg.content.clone(), msg.timestamp.clone()));
        
        // Keep only last 100 messages to prevent memory bloat
        if self.messages.len() > 100 {
            self.messages.remove(0);
        }

        // Broadcast to all subscribers
        self.broadcast_message(msg.user_id, msg.content, msg.timestamp);
        
        println!("Message broadcast to {} subscribers in channel {}", self.subscribers.len(), self.channel_id);
    }
}

impl Handler<GetChannelHistory> for ChannelActor {
    type Result = ();

    fn handle(&mut self, msg: GetChannelHistory, _: &mut Context<Self>) {
        // Send recent messages to requesting user
        let history: Vec<FrontendResponse> = self.messages
            .iter()
            .rev()  // Most recent first
            .take(50)  // Last 50 messages
            .map(|(user_id, content, timestamp)| {
                FrontendResponse {
                    message_type: "history".to_string(),
                    channel_id: Some(self.channel_id),
                    content: Some(content.clone()),
                    user_id: Some(*user_id),
                    timestamp: Some(timestamp.clone()),
                }
            })
            .collect();

        // Send history to user
        for response in history {
            let response_json = serde_json::to_string(&response).unwrap();
            self.gateway_addr.do_send(BroadcastMessage {
                channel_id: self.channel_id,
                content: response_json,
                user_id: msg.user_id,
                recipients: vec![msg.user_id],
            });
        }
    }
} 