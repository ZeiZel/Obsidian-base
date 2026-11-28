use async_trait::async_trait;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, DbErr, EntityTrait, QueryFilter, QueryOrder,
    QuerySelect, Set,
};

use crate::tasks::{
    application::repository::{StorageError, TaskPage, TaskRepository},
    domain::{Task, Title},
};

use super::dao::{self, ActiveModel, Column, Entity};

pub struct PostgresTaskRepository {
    db: DatabaseConnection,
}

impl PostgresTaskRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

fn storage_error(error: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> StorageError {
    StorageError::from(error.into())
}

fn to_domain(row: dao::Model) -> Result<Task, StorageError> {
    Ok(Task {
        id: row.id,
        title: Title::new(&row.title).map_err(storage_error)?,
        done: row.done,
    })
}

#[async_trait]
impl TaskRepository for PostgresTaskRepository {
    async fn insert(&self, title: Title) -> Result<Task, StorageError> {
        let model = ActiveModel {
            title: Set(title.into_string()),
            ..Default::default()
        };
        to_domain(model.insert(&self.db).await.map_err(storage_error)?)
    }

    async fn find(&self, id: i32) -> Result<Option<Task>, StorageError> {
        Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(storage_error)?
            .map(to_domain)
            .transpose()
    }

    async fn page(&self, page: TaskPage) -> Result<Vec<Task>, StorageError> {
        let mut query = Entity::find()
            .order_by_asc(Column::Id)
            .limit(page.limit)
            .offset(page.offset);
        if let Some(done) = page.done {
            query = query.filter(Column::Done.eq(done));
        }
        query
            .all(&self.db)
            .await
            .map_err(storage_error)?
            .into_iter()
            .map(to_domain)
            .collect()
    }

    async fn set_done(&self, id: i32, done: bool) -> Result<Option<Task>, StorageError> {
        let update = ActiveModel {
            id: Set(id),
            done: Set(done),
            ..Default::default()
        };
        match update.update(&self.db).await {
            Ok(row) => to_domain(row).map(Some),
            Err(DbErr::RecordNotUpdated) => Ok(None),
            Err(error) => Err(storage_error(error)),
        }
    }

    async fn delete(&self, id: i32) -> Result<bool, StorageError> {
        let result = Entity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(storage_error)?;
        Ok(result.rows_affected != 0)
    }
}
