//! Declarative, fail-closed permission checks for Actix Web handlers.

extern crate self as actix_permissions;

mod config;
mod error;
mod middleware;
mod permissions;
mod provider;
mod response;

pub use actix_permissions_macros::permissions;
pub use config::PermissionConfig;
pub use error::ProviderError;
#[doc(hidden)]
pub use middleware::authorize_request;
pub use permissions::{InvalidPermission, Permission, PermissionMode};
pub use provider::{AccessDecision, PermissionProvider};
