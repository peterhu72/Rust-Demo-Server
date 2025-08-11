use actix::prelude::{Message, Recipient};
use uuid::Uuid;
use serde::{Serialize, Deserialize};

#[derive(Message)]
#[rtype(result = "()")]
pub struct WsMessage(pub String);

// Connection messages
#[derive(Message)]
#[rtype(result = "()")]
pub struct Connect {
    pub addr: Recipient<WsMessage>,
    pub workspace_id: Uuid,
    pub user_id: Uuid,
}

#[derive(Message)]
#[rtype(result = "()")]
pub struct Disconnect {
    pub workspace_id: Uuid,
    pub user_id: Uuid,
}

// Gateway routing messages
#[derive(Message)]
#[rtype(result = "()")]
pub struct RouteMessage {
    pub user_id: Uuid,
    pub channel_id: Uuid,
    pub content: String,
}

#[derive(Message)]
#[rtype(result = "()")]
pub struct BroadcastMessage {
    pub channel_id: Uuid,
    pub content: String,
    pub user_id: Uuid,
    pub recipients: Vec<Uuid>,
}

// Channel registration messages
#[derive(Message)]
#[rtype(result = "()")]
pub struct RegisterChannel {
    pub channel_id: Uuid,
    pub channel_actor: actix::Addr<crate::channel::ChannelActor>,
}

// Channel subscription messages
#[derive(Message)]
#[rtype(result = "()")]
pub struct SubscribeToChannel {
    pub user_id: Uuid,
    pub channel_id: Uuid,
}

#[derive(Message)]
#[rtype(result = "()")]
pub struct UnsubscribeFromChannel {
    pub user_id: Uuid,
    pub channel_id: Uuid,
}

// Channel management messages
#[derive(Message)]
#[rtype(result = "()")]
pub struct NewMessage {
    pub user_id: Uuid,
    pub content: String,
    pub timestamp: String,
}

#[derive(Message)]
#[rtype(result = "()")]
pub struct GetChannelHistory {
    pub user_id: Uuid,
    pub channel_id: Uuid,
}

// Frontend message types (JSON)
#[derive(Serialize, Deserialize)]
pub struct FrontendMessage {
    pub message_type: String,
    pub channel_id: Option<Uuid>,
    pub channel_ids: Option<Vec<Uuid>>,  // New field for batch operations
    pub content: Option<String>,
    pub user_id: Option<Uuid>,
}

#[derive(Serialize, Deserialize)]
pub struct FrontendResponse {
    pub message_type: String,
    pub channel_id: Option<Uuid>,
    pub content: Option<String>,
    pub user_id: Option<Uuid>,
    pub timestamp: Option<String>,
}

#[derive(Message)]
#[rtype(result = "()")]
pub struct SubscribeToChannelBatch {
    pub user_id: Uuid,
    pub channel_ids: Vec<Uuid>,
}

#[derive(Message)]
#[rtype(result = "()")]
pub struct UnsubscribeFromChannelBatch {
    pub user_id: Uuid,
    pub channel_ids: Vec<Uuid>,
}