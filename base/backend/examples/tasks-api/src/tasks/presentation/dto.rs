use serde::{Deserialize, Serialize};

use crate::tasks::domain::Task;

#[derive(Deserialize)]
pub struct CreateTask {
    pub title: String,
}

#[derive(Deserialize)]
pub struct ChangeStatus {
    pub done: bool,
}

#[derive(Deserialize)]
pub struct ListTasks {
    pub done: Option<bool>,
    pub limit: Option<u64>,
    pub offset: Option<u32>,
}

#[derive(Serialize)]
pub struct TaskDto {
    pub id: i32,
    pub title: String,
    pub done: bool,
}

impl From<Task> for TaskDto {
    fn from(task: Task) -> Self {
        Self {
            id: task.id,
            title: task.title.into_string(),
            done: task.done,
        }
    }
}
