use actix_web::{
    get, post,
    error::ResponseError,
    web::Path,
    web::Data,
    web::Json,
    HttpResponse,
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use derive_more::{Display, Error};
use log::{info, warn};
use crate::repository::TaskRepository;
use crate::model::task::Task;

#[derive(Serialize, Deserialize, Debug)]
pub struct TaskIdentifier {
    pub task_global_id: String,
}

#[derive(Deserialize, Debug)]
pub struct CreateTaskRequest {
    pub task_name: String,
    pub task_description: String,
}

#[derive(Debug, Display, Error)]
pub enum TaskError {
    #[display(fmt = "Task not found: {}", task_id)]
    TaskNotFound { task_id: String },
    #[display(fmt = "Invalid task ID format")]
    InvalidTaskId,
    #[display(fmt = "Internal server error")]
    InternalError,
}

impl ResponseError for TaskError {
    fn status_code(&self) -> StatusCode {
        match self {
            TaskError::TaskNotFound { .. } => StatusCode::NOT_FOUND,
            TaskError::InvalidTaskId => StatusCode::BAD_REQUEST,
            TaskError::InternalError => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

#[get("/task/{task_global_id}")]
pub async fn get_task(
    path: Path<TaskIdentifier>,
    repository: Data<TaskRepository>,
) -> Result<HttpResponse, TaskError> {
    let task_id = &path.task_global_id;
    
    // Log when this route is called
    info!("GET /task/{} called", task_id);
    
    // Try to get task from repository
    match repository.get_task(task_id).await {
        Some(task) => {
            info!("Task {} found", task_id);
            Ok(HttpResponse::Ok()
                .content_type("application/json")
                .json(task))
        }
        None => {
            warn!("Task {} not found", task_id);
            Err(TaskError::TaskNotFound {
                task_id: task_id.clone(),
            })
        }
    }
}

#[post("/task")]
pub async fn create_task(
    request: Json<CreateTaskRequest>,
    repository: Data<TaskRepository>,
) -> Result<HttpResponse, TaskError> {
    info!("POST /task called with name: {}", request.task_name);
    
    // Create new task
    let task = Task::new(request.task_name.clone(), request.task_description.clone());
    let created_task = repository.create_task(task).await;
    
    info!("Task created with ID: {}", created_task.task_global_id);
    
    Ok(HttpResponse::Created()
        .content_type("application/json")
        .json(created_task))
}