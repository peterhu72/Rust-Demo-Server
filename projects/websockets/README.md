# WebSocket Chat Server

A simple WebSocket-based chat server built with Rust and Actix-web that supports room-based messaging and direct messaging between clients.

## Features

- **Room-based Chat**: Clients can join specific rooms using UUIDs
- **Broadcast Messaging**: Send messages to all users in a room
- **Direct Messaging**: Send private messages to specific users using `\w <client_id> <message>`
- **Connection Management**: Automatic handling of connections, disconnections, and heartbeats
- **Simple Testing**: Use multiple browser tabs for easy testing

## Quick Start

### 1. Start the Server

```bash
cd websockets
cargo run
```

The server will start on `http://localhost:8080`

### 2. Test with Multiple Browser Tabs

1. Open `client.html` in multiple browser tabs
2. Enter the same Room ID in all tabs (e.g., `550e8400-e29b-41d4-a716-446655440000`)
3. Click "Connect" in each tab
4. Start chatting! Messages will appear in all tabs

## Usage Examples

### Room Connection

Connect to a room using a UUID:
```
ws://localhost:8080/550e8400-e29b-41d4-a716-446655440000
```

### Message Types

#### Broadcast Message
Send a message to all users in the room:
```
Hello everyone!
```

#### Direct Message
Send a private message to a specific user:
```
\w 550e8400-e29b-41d4-a716-446655440001 Hello there!
```

## Testing with Multiple Tabs

The easiest way to test your WebSocket server:

1. **Open multiple tabs** of `client.html` in your browser
2. **Use the same Room ID** in all tabs
3. **Connect all tabs** to the same room
4. **Send messages** from different tabs - they'll appear in all tabs!
5. **Try direct messages** between tabs using the client IDs shown

**Pro tip:** You can also test with different browsers (Chrome, Firefox, Safari) for even more realistic testing!

## API Reference

### WebSocket Endpoint

- **URL**: `ws://localhost:8080/{room_id}`
- **Method**: WebSocket upgrade
- **Parameters**: 
  - `room_id`: UUID of the room to join

### Message Format

#### Incoming Messages (from server)
- **Join Notification**: `"{client_id} just joined!"`
- **Disconnect Notification**: `"{client_id} disconnected."`
- **Broadcast Messages**: Any text message from other users
- **Direct Messages**: Messages sent specifically to you

#### Outgoing Messages (to server)
- **Broadcast**: Any text message (sent to all users in room)
- **Direct**: `\w {target_client_id} {message}`

## Client Features

The `client.html` file provides a complete web interface with:
- **Connection status** display
- **Room and client ID** tracking
- **Message history** with timestamps
- **Support for both broadcast and direct messages**
- **Real-time message updates**
- **Color-coded messages** (system, received, sent)
- **Enter key support** for quick messaging

## Server Components

### Lobby Actor (`lobby.rs`)
- Manages room membership
- Handles client connections/disconnections
- Routes messages between clients
- Maintains session state

### WebSocket Connection (`ws.rs`)
- Handles individual client connections
- Manages heartbeat/ping-pong
- Processes incoming messages
- Sends messages to clients

### Message Types (`messages.rs`)
- `Connect`: New client connection
- `Disconnect`: Client disconnection
- `ClientActorMessage`: Client-to-client messages
- `WsMessage`: WebSocket message wrapper

## Development

### Building

```bash
cargo build
```

### Running Tests

```bash
cargo test
```

### Adding New Features

1. **New Message Types**: Add to `messages.rs`
2. **New Handlers**: Implement `Handler` trait in `lobby.rs`
3. **Client Features**: Extend the HTML client

## Troubleshooting

### Common Issues

1. **Connection Refused**: Ensure server is running on port 8080
2. **Invalid UUID**: Use proper UUID format (e.g., `550e8400-e29b-41d4-a716-446655440000`)
3. **Direct Message Not Working**: Ensure target client ID is correct and client is online
4. **Messages Not Appearing**: Check that all tabs are connected to the same room

### Debug Mode

Run server with debug logging:
```bash
RUST_LOG=debug cargo run
```

## Dependencies

### Server
- `actix-web`: Web framework
- `actix-web-actors`: WebSocket actor support
- `actix`: Actor framework
- `uuid`: UUID generation and parsing

## License

This project is open source and available under the MIT License. 