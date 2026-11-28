use std::sync::Arc;

use thiserror::Error;

use crate::tasks::domain::{InvalidTitle, Task, Title};

use super::repository::{StorageError, TaskPage, TaskRepository};

#[derive(Clone)]
pub struct TaskService {
    repository: Arc<dyn TaskRepository>,
}

#[derive(Debug, Error)]
pub enum TaskError {
    #[error(transparent)]
    InvalidTitle(#[from] InvalidTitle),
    #[error("task not found")]
    NotFound,
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl TaskService {
    pub fn new(repository: Arc<dyn TaskRepository>) -> Self {
        Self { repository }
    }

    pub async fn create(&self, title: &str) -> Result<Task, TaskError> {
        let title = Title::new(title)?;
        Ok(self.repository.insert(title).await?)
    }

    pub async fn find(&self, id: i32) -> Result<Task, TaskError> {
        self.repository.find(id).await?.ok_or(TaskError::NotFound)
    }

    pub async fn list(
        &self,
        done: Option<bool>,
        limit: Option<u64>,
        offset: Option<u32>,
    ) -> Result<Vec<Task>, TaskError> {
        let page = TaskPage {
            done,
            limit: limit.unwrap_or(20).clamp(1, 100),
            offset: u64::from(offset.unwrap_or(0)),
        };
        Ok(self.repository.page(page).await?)
    }

    pub async fn change_status(&self, id: i32, done: bool) -> Result<Task, TaskError> {
        self.repository
            .set_done(id, done)
            .await?
            .ok_or(TaskError::NotFound)
    }

    pub async fn remove(&self, id: i32) -> Result<(), TaskError> {
        if self.repository.delete(id).await? {
            Ok(())
        } else {
            Err(TaskError::NotFound)
        }
    }
}
