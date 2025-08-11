# ActixTestService

A thread-safe, concurrent, manageable Actix web server with proper error handling and configurable API routing.

## Features

- **Thread-safe**: Uses Arc<RwLock<>> for safe concurrent access
- **Concurrent**: Built on Actix web for high-performance async handling
- **Manageable**: Structured logging and error handling
- **Configurable**: Environment-based configuration
- **Error Handling**: Comprehensive error types and proper HTTP status codes
- **API Routing**: RESTful API with proper routing structure

## Quick Start

### Prerequisites

- Rust 1.70+ and Cargo

### Running the Service

1. **Clone and navigate to the project:**
   ```bash
   cd projects/ActixTestService
   ```

2. **Run the service:**
   ```bash
   cargo run
   ```

3. **The service will start on `http://127.0.0.1:8080`**

## API Endpoints

### Health Check
- **GET** `/health`
- Returns service status and version information

### Task Management
- **GET** `/api/task/{task_global_id}`
- Retrieves a task by its global ID
- Prints to logs when called
- Returns 404 if task not found

## Configuration

The service can be configured using environment variables:

- `HOST`: Server host (default: 127.0.0.1)
- `PORT`: Server port (default: 8080)
- `RUST_LOG`: Log level (default: debug)

Example:
```bash
HOST=0.0.0.0 PORT=3000 RUST_LOG=info cargo run
```

## Project Structure

```
ActixTestService/
├── src/
│   ├── main.rs          # Application entry point
│   └── config.rs        # Configuration management
├── api/
│   ├── mod.rs           # API module exports
│   ├── task.rs          # Task-related endpoints
│   └── health.rs        # Health check endpoint
├── model/
│   ├── mod.rs           # Model module exports
│   └── task.rs          # Task data model
├── repository/
│   ├── mod.rs           # Repository layer
│   └── ddb.rs           # DynamoDB integration (future)
└── Cargo.toml           # Dependencies and metadata
```

## Testing the API

### Health Check
```bash
curl http://127.0.0.1:8080/health
```

### Get Task
```bash
curl http://127.0.0.1:8080/api/task/12345
```

## Logging

The service uses structured logging with different levels:
- `debug`: Detailed debug information
- `info`: General information about requests
- `warn`: Warning messages (e.g., task not found)
- `error`: Error messages

## Future Enhancements

- Database integration (DynamoDB)
- Additional CRUD operations for tasks
- Authentication and authorization
- Request/response validation
- Rate limiting
- Metrics and monitoring 