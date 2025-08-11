use serde::{Serialize, Deserialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum TaskState {
    NotStarted,
    InProgress,
    Completed,
    Paused,
    Failed
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Task {
    pub task_global_id: Uuid,
    pub task_name: String,
    pub task_description: String,
    pub task_status: TaskState,
    pub task_created_at: DateTime<Utc>,
    pub task_updated_at: DateTime<Utc>,
}

impl Task { 
    pub fn new(task_name: String, task_description: String) -> Task {
        Task {
            task_global_id: Uuid::new_v4(),
            task_name,
            task_description,
            task_status: TaskState::NotStarted,
            task_created_at: Utc::now(),
            task_updated_at: Utc::now(),
        }
    }

    pub fn can_transition_to(&self, new_state: TaskState) -> bool {
        self.task_status != new_state
    }

    pub fn update_status(&mut self, new_status: TaskState) {
        self.task_status = new_status;
        self.task_updated_at = Utc::now();
    }
}
