use actix_web::{HttpRequest, HttpResponse, web};

use crate::{AccessDecision, Permission, PermissionConfig, PermissionMode, response};

/// Checks a request against its Actix-registered permission configuration.
///
/// This function is the runtime entry point used by the `#[permissions]` macro. If no
/// `web::Data<PermissionConfig>` is registered, authorization fails closed with HTTP 500.
#[doc(hidden)]
pub async fn authorize_request(
    request: &HttpRequest,
    permissions: &[Permission],
    mode: PermissionMode,
) -> Result<(), Box<HttpResponse>> {
    let Some(config) = request.app_data::<web::Data<PermissionConfig>>() else {
        return Err(Box::new(response::internal_error()));
    };

    match config
        .provider()
        .authorize(request, permissions, mode)
        .await
    {
        Ok(AccessDecision::Allowed) => Ok(()),
        Ok(AccessDecision::Unauthenticated) => {
            Err(Box::new(config.unauthenticated_response(request)))
        }
        Ok(AccessDecision::Denied) => Err(Box::new(config.denied_response(request))),
        Err(_) => Err(Box::new(config.provider_error_response(request))),
    }
}
