//! Declarative, fail-closed permission checks for Actix Web handlers.

mod config;
mod error;
mod permissions;
mod provider;

pub use config::PermissionConfig;
pub use error::ProviderError;
pub use permissions::{InvalidPermission, Permission, PermissionMode};
pub use provider::{AccessDecision, PermissionProvider};
