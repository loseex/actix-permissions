use actix_web::HttpRequest;
use async_trait::async_trait;

use crate::{Permission, PermissionMode, ProviderError};

/// The result of an authorization check made by an application provider.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AccessDecision {
    /// The caller satisfies the requested permission policy.
    Allowed,
    /// The request has no authenticated caller.
    Unauthenticated,
    /// The authenticated caller does not satisfy the requested permission policy.
    Denied,
}

/// Application-defined asynchronous authorization logic.
///
/// Providers are responsible for identifying the caller from trusted request context and
/// checking the requested permissions against the application's authorization source.
#[async_trait(?Send)]
pub trait PermissionProvider: Send + Sync + 'static {
    /// Evaluates the requested permissions for the current request.
    async fn authorize(
        &self,
        request: &HttpRequest,
        permissions: &[Permission],
        mode: PermissionMode,
    ) -> Result<AccessDecision, ProviderError>;
}
