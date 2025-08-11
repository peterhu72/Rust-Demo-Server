pub mod ddb;

use crate::model::task::Task;
use std::sync::Arc;
use tokio::sync::RwLock;
use std::collections::HashMap;

pub struct TaskRepository {
    tasks: Arc<RwLock<HashMap<String, Task>>>,
}

impl TaskRepository {
    pub fn new() -> Self {
        Self {
            tasks: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn get_task(&self, task_id: &str) -> Option<Task> {
        let tasks = self.tasks.read().await;
        tasks.get(task_id).cloned()
    }

    pub async fn create_task(&self, task: Task) -> Task {
        let mut tasks = self.tasks.write().await;
        let task_id = task.task_global_id.to_string();
        tasks.insert(task_id.clone(), task.clone());
        task
    }

    pub async fn update_task(&self, task_id: &str, task: Task) -> Option<Task> {
        let mut tasks = self.tasks.write().await;
        tasks.insert(task_id.to_string(), task.clone());
        Some(task)
    }

    pub async fn delete_task(&self, task_id: &str) -> Option<Task> {
        let mut tasks = self.tasks.write().await;
        tasks.remove(task_id)
    }
}
