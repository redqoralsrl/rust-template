mod aggregator;
pub mod error;
pub mod repository;
pub mod service;

pub use aggregator::{AggregatorRepository, AggregatorService};
pub use error::Error;
