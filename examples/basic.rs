use std::{collections::HashSet, io};

use actix_permissions::{
    AccessDecision, Permission, PermissionConfig, PermissionMode, PermissionProvider,
    ProviderError, permissions,
};
use actix_web::{App, HttpMessage, HttpRequest, HttpResponse, HttpServer, dev::Service, web};
use async_trait::async_trait;

struct AuthenticatedIdentity {
    permissions: HashSet<String>,
}

struct ExtensionProvider;

#[async_trait(?Send)]
impl PermissionProvider for ExtensionProvider {
    async fn authorize(
        &self,
        request: &HttpRequest,
        required: &[Permission],
        mode: PermissionMode,
    ) -> Result<AccessDecision, ProviderError> {
        let extensions = request.extensions();
        let Some(identity) = extensions.get::<AuthenticatedIdentity>() else {
            return Ok(AccessDecision::Unauthenticated);
        };

        let allowed = match mode {
            PermissionMode::All => required
                .iter()
                .all(|permission| identity.permissions.contains(permission.as_str())),
            PermissionMode::Any => required
                .iter()
                .any(|permission| identity.permissions.contains(permission.as_str())),
        };

        Ok(if allowed {
            AccessDecision::Allowed
        } else {
            AccessDecision::Denied
        })
    }
}

#[permissions("tenant.read")]
#[actix_web::get("/tenant")]
async fn get_tenant() -> HttpResponse {
    HttpResponse::Ok().body("tenant data")
}

#[actix_web::main]
async fn main() -> io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .app_data(web::Data::new(PermissionConfig::new(ExtensionProvider)))
            .wrap_fn(|request, service| {
                // Demo identity only. A real application must insert this after authenticating
                // a trusted credential, never by copying permission values from client input.
                request.extensions_mut().insert(AuthenticatedIdentity {
                    permissions: HashSet::from(["tenant.read".to_owned()]),
                });
                service.call(request)
            })
            .service(get_tenant)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
