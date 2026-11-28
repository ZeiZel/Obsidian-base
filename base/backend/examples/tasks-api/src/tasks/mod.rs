//! Модуль задач: экспортирует сборку маршрутов, сервис и адаптер PostgreSQL для lib::app.

mod application;
mod domain;
mod infrastructure;
mod presentation;

pub(crate) use application::service::TaskService;
pub(crate) use infrastructure::repository as postgres;
pub(crate) use presentation::controller::routes;
