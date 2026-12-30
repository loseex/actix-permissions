use std::sync::Arc;

use actix_web::{HttpRequest, HttpResponse};

use crate::PermissionProvider;

type ResponseFactory = Arc<dyn Fn(&HttpRequest) -> HttpResponse + Send + Sync>;

/// Provider and response configuration for protected handlers.
///
/// Register this value as Actix application or scope data, for example with
/// `web::Data::new(PermissionConfig::new(provider))`.
pub struct PermissionConfig {
    provider: Arc<dyn PermissionProvider>,
    unauthenticated_response: ResponseFactory,
    denied_response: ResponseFactory,
    provider_error_response: ResponseFactory,
}

impl PermissionConfig {
    /// Creates configuration using an application-defined provider.
    pub fn new(provider: impl PermissionProvider) -> Self {
        Self {
            provider: Arc::new(provider),
            unauthenticated_response: Arc::new(|_| HttpResponse::Unauthorized().finish()),
            denied_response: Arc::new(|_| HttpResponse::Forbidden().finish()),
            provider_error_response: Arc::new(|_| HttpResponse::InternalServerError().finish()),
        }
    }

    /// Replaces the response returned when the provider reports an unauthenticated caller.
    pub fn on_unauthenticated(
        mut self,
        response: impl Fn(&HttpRequest) -> HttpResponse + Send + Sync + 'static,
    ) -> Self {
        self.unauthenticated_response = Arc::new(response);
        self
    }

    /// Replaces the response returned when the provider denies access.
    pub fn on_denied(
        mut self,
        response: impl Fn(&HttpRequest) -> HttpResponse + Send + Sync + 'static,
    ) -> Self {
        self.denied_response = Arc::new(response);
        self
    }

    /// Replaces the generic response returned when authorization cannot be completed.
    pub fn on_provider_error(
        mut self,
        response: impl Fn(&HttpRequest) -> HttpResponse + Send + Sync + 'static,
    ) -> Self {
        self.provider_error_response = Arc::new(response);
        self
    }

    pub(crate) fn provider(&self) -> &dyn PermissionProvider {
        self.provider.as_ref()
    }

    pub(crate) fn unauthenticated_response(&self, request: &HttpRequest) -> HttpResponse {
        (self.unauthenticated_response)(request)
    }

    pub(crate) fn denied_response(&self, request: &HttpRequest) -> HttpResponse {
        (self.denied_response)(request)
    }

    pub(crate) fn provider_error_response(&self, request: &HttpRequest) -> HttpResponse {
        (self.provider_error_response)(request)
    }
}
