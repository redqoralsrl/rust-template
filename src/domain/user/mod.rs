// pub use로 flat re-export. 외부에서 domain::user::User처럼 짧게 접근 가능.
pub mod error;
pub mod repository;
pub mod service;
mod user;

pub use error::Error;
pub use user::{User, UserRepository, UserService};
