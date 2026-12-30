use std::io;

use actix_permissions::{
    AccessDecision, Permission, PermissionConfig, PermissionMode, PermissionProvider,
    ProviderError, permissions,
};
use actix_web::{App, HttpMessage, HttpRequest, HttpResponse, HttpServer, dev::Service, web};
use async_trait::async_trait;

struct AuthenticatedIdentity {
    is_administrator: bool,
}

struct RbacProvider;

impl RbacProvider {
    fn role_grants(identity: &AuthenticatedIdentity, permission: &str) -> bool {
        if identity.is_administrator {
            matches!(
                permission,
                "tenant.read" | "tenant.update" | "tenant.delete"
            )
        } else {
            permission == "tenant.read"
        }
    }
}

#[async_trait(?Send)]
impl PermissionProvider for RbacProvider {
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
                .all(|permission| Self::role_grants(identity, permission.as_str())),
            PermissionMode::Any => required
                .iter()
                .any(|permission| Self::role_grants(identity, permission.as_str())),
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

#[permissions("tenant.delete")]
#[actix_web::post("/tenant/delete")]
async fn delete_tenant() -> HttpResponse {
    HttpResponse::NoContent().finish()
}

#[actix_web::main]
async fn main() -> io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .app_data(web::Data::new(
                PermissionConfig::new(RbacProvider)
                    .on_denied(|_| HttpResponse::Forbidden().body("Access denied")),
            ))
            .wrap_fn(|request, service| {
                // Demo identity only. A production application must derive the role from
                // verified authentication state, not from an untrusted request field.
                request.extensions_mut().insert(AuthenticatedIdentity {
                    is_administrator: false,
                });
                service.call(request)
            })
            .service(get_tenant)
            .service(delete_tenant)
    })
    .bind(("127.0.0.1", 8081))?
    .run()
    .await
}
