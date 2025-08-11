use crate::messages::{Connect, Disconnect, RouteMessage, BroadcastMessage, SubscribeToChannel, UnsubscribeFromChannel, SubscribeToChannelBatch, UnsubscribeFromChannelBatch, WsMessage, NewMessage, RegisterChannel};
use actix::prelude::{Actor, Context, Handler, Recipient, Addr};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

type Socket = Recipient<WsMessage>;

pub struct GatewayActor {
    workspace_id: Uuid,
    user_connections: HashMap<Uuid, Socket>,  // user_id -> connection
    user_subscriptions: HashMap<Uuid, HashSet<Uuid>>,  // user_id -> channels
    channel_actors: HashMap<Uuid, Addr<crate::channel::ChannelActor>>,  // channel_id -> channel_actor
}

impl GatewayActor {
    pub fn new(workspace_id: Uuid) -> GatewayActor {
        GatewayActor {
            workspace_id,
            user_connections: HashMap::new(),
            user_subscriptions: HashMap::new(),
            channel_actors: HashMap::new(),
        }
    }

    pub fn register_channel_actor(&mut self, channel_id: Uuid, channel_actor: Addr<crate::channel::ChannelActor>) {
        self.channel_actors.insert(channel_id, channel_actor);
    }

    fn send_message(&self, message: &str, user_id: &Uuid) {
        if let Some(socket_recipient) = self.user_connections.get(user_id) {
            let _ = socket_recipient.do_send(WsMessage(message.to_owned()));
        } else {
            println!("attempting to send message but couldn't find user id: {}", user_id);
        }
    }
}

impl Actor for GatewayActor {
    type Context = Context<Self>;
}

impl Handler<Connect> for GatewayActor {
    type Result = ();

    fn handle(&mut self, msg: Connect, _: &mut Context<Self>) {
        // Store user connection
        self.user_connections.insert(msg.user_id, msg.addr);
        self.user_subscriptions.insert(msg.user_id, HashSet::new());

        // Welcome message
        self.send_message(&format!("Welcome to workspace {}!", self.workspace_id), &msg.user_id);
        
        println!("User {} connected to workspace {}", msg.user_id, self.workspace_id);
    }
}

impl Handler<Disconnect> for GatewayActor {
    type Result = ();

    fn handle(&mut self, msg: Disconnect, _: &mut Context<Self>) {
        // Remove user connection
        self.user_connections.remove(&msg.user_id);
        self.user_subscriptions.remove(&msg.user_id);

        println!("User {} disconnected from workspace {}", msg.user_id, self.workspace_id);
    }
}

impl Handler<RegisterChannel> for GatewayActor {
    type Result = ();

    fn handle(&mut self, msg: RegisterChannel, _: &mut Context<Self>) {
        self.channel_actors.insert(msg.channel_id, msg.channel_actor);
        println!("Channel {} registered with gateway {}", msg.channel_id, self.workspace_id);
    }
}

impl Handler<RouteMessage> for GatewayActor {
    type Result = ();

    fn handle(&mut self, msg: RouteMessage, _: &mut Context<Self>) {
        // Route message to appropriate channel actor
        if let Some(channel_actor) = self.channel_actors.get(&msg.channel_id) {
            channel_actor.do_send(NewMessage {
                user_id: msg.user_id,
                content: msg.content,
                timestamp: chrono::Utc::now().to_rfc3339(),
            });
        } else {
            println!("Channel {} not found in workspace {}", msg.channel_id, self.workspace_id);
        }
    }
}

impl Handler<BroadcastMessage> for GatewayActor {
    type Result = ();

    fn handle(&mut self, msg: BroadcastMessage, _: &mut Context<Self>) {
        // Send message to all recipients
        for user_id in &msg.recipients {
            let response = serde_json::to_string(&crate::messages::FrontendResponse {
                message_type: "message".to_string(),
                channel_id: Some(msg.channel_id),
                content: Some(msg.content.clone()),
                user_id: Some(msg.user_id),
                timestamp: Some(chrono::Utc::now().to_rfc3339()),
            }).unwrap();
            
            self.send_message(&response, user_id);
        }
    }
}

impl Handler<SubscribeToChannel> for GatewayActor {
    type Result = ();

    fn handle(&mut self, msg: SubscribeToChannel, _: &mut Context<Self>) {
        // Add user to channel subscription
        if let Some(subscriptions) = self.user_subscriptions.get_mut(&msg.user_id) {
            subscriptions.insert(msg.channel_id);
        }

        // Notify channel actor
        if let Some(channel_actor) = self.channel_actors.get(&msg.channel_id) {
            channel_actor.do_send(SubscribeToChannel {
                user_id: msg.user_id,
                channel_id: msg.channel_id,
            });
        }

        println!("User {} subscribed to channel {}", msg.user_id, msg.channel_id);
    }
}

impl Handler<UnsubscribeFromChannel> for GatewayActor {
    type Result = ();

    fn handle(&mut self, msg: UnsubscribeFromChannel, _: &mut Context<Self>) -> Self::Result {
        // Remove user from channel subscription
        if let Some(user_subs) = self.user_subscriptions.get_mut(&msg.user_id) {
            user_subs.remove(&msg.channel_id);
        }

        // Forward to channel actor
        if let Some(channel_actor) = self.channel_actors.get(&msg.channel_id) {
            channel_actor.do_send(msg);
        }
    }
}

impl Handler<SubscribeToChannelBatch> for GatewayActor {
    type Result = ();

    fn handle(&mut self, msg: SubscribeToChannelBatch, _: &mut Context<Self>) -> Self::Result {
        // Add user to all channel subscriptions
        let user_subs = self.user_subscriptions.entry(msg.user_id).or_insert_with(HashSet::new);
        
        for channel_id in &msg.channel_ids {
            user_subs.insert(*channel_id);
            
            // Forward to each channel actor
            if let Some(channel_actor) = self.channel_actors.get(channel_id) {
                channel_actor.do_send(SubscribeToChannel {
                    user_id: msg.user_id,
                    channel_id: *channel_id,
                });
            }
        }
    }
}

impl Handler<UnsubscribeFromChannelBatch> for GatewayActor {
    type Result = ();

    fn handle(&mut self, msg: UnsubscribeFromChannelBatch, _: &mut Context<Self>) -> Self::Result {
        // Remove user from all channel subscriptions
        if let Some(user_subs) = self.user_subscriptions.get_mut(&msg.user_id) {
            for channel_id in &msg.channel_ids {
                user_subs.remove(channel_id);
                
                // Forward to each channel actor
                if let Some(channel_actor) = self.channel_actors.get(channel_id) {
                    channel_actor.do_send(UnsubscribeFromChannel {
                        user_id: msg.user_id,
                        channel_id: *channel_id,
                    });
                }
            }
        }
    }
} 