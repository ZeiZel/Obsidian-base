use async_trait::async_trait;
use thiserror::Error;

use crate::tasks::domain::{Task, Title};

#[derive(Debug, Error)]
#[error("task storage operation failed")]
pub struct StorageError(#[from] Box<dyn std::error::Error + Send + Sync>);

pub struct TaskPage {
    pub done: Option<bool>,
    pub limit: u64,
    pub offset: u64,
}

#[async_trait]
pub trait TaskRepository: Send + Sync {
    async fn insert(&self, title: Title) -> Result<Task, StorageError>;
    async fn find(&self, id: i32) -> Result<Option<Task>, StorageError>;
    async fn page(&self, page: TaskPage) -> Result<Vec<Task>, StorageError>;
    async fn set_done(&self, id: i32, done: bool) -> Result<Option<Task>, StorageError>;
    async fn delete(&self, id: i32) -> Result<bool, StorageError>;
}
