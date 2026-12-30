# actix-permissions

`actix-permissions` is a small, storage-agnostic authorization library for Actix Web 4. It provides the `#[permissions(...)]` attribute, an asynchronous provider contract, fail-closed request checks, and customizable HTTP denial responses. Authentication and the source of permission data remain the application's responsibility.

## Installation

Add the library and Actix Web to your application. Provider implementations also use `async-trait`:

```toml
[dependencies]
actix-permissions = { git = "https://github.com/loseex/actix-permissions", branch = "stable" }
actix-web = "4"
async-trait = "0.1"
```

## Protecting a handler

The attribute accepts one or more non-empty permission strings. Multiple permissions require **all** permissions by default. Set `mode = "any"` to allow a caller with at least one of them.

```rust
use actix_permissions::permissions;
use actix_web::{HttpResponse, get};

#[permissions("tenant.read")]
#[get("/tenant")]
async fn get_tenant() -> HttpResponse {
    HttpResponse::Ok().finish()
}

#[permissions("tenant.read", "tenant.list", mode = "any")]
#[get("/tenants")]
async fn list_tenants() -> HttpResponse {
    HttpResponse::Ok().finish()
}
```

The procedural macro creates a wrapper that performs authorization before calling the original function. The handler body does not need an `HttpRequest` argument. The route and the protected handler must be registered with Actix as usual.

## Registering an authorization provider

Implement `PermissionProvider` to identify the caller from trusted application context and evaluate the requested permissions using your JWT claims, database, external authorization service, RBAC/ABAC rules, or other policy source. Never treat a permission list supplied directly by the client as trusted authorization data.

```rust
use actix_permissions::{
    AccessDecision, Permission, PermissionMode, PermissionProvider, ProviderError,
};
use actix_web::{HttpMessage, HttpRequest};
use async_trait::async_trait;
use std::collections::HashSet;

struct AppPermissionProvider;
struct AuthenticatedIdentity {
    permissions: HashSet<String>,
}

#[async_trait(?Send)]
impl PermissionProvider for AppPermissionProvider {
    async fn authorize(
        &self,
        request: &HttpRequest,
        required: &[Permission],
        mode: PermissionMode,
    ) -> Result<AccessDecision, ProviderError> {
        // Read an identity established by trusted authentication middleware,
        // then consult the application's authorization source.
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
```

`AuthenticatedIdentity` above is an application type that must be populated only after authentication succeeds. The complete runnable examples show the necessary Actix imports and registration.

Register the provider as `web::Data<PermissionConfig>` on the application or a scope:

```rust
use actix_permissions::PermissionConfig;
use actix_web::web;

let permission_config = web::Data::new(PermissionConfig::new(AppPermissionProvider));
let app = actix_web::App::new().app_data(permission_config);
```

Scope-level data can override the application-level permission configuration. If no `PermissionConfig` is registered for a protected request, the library returns HTTP 500 and does not invoke the handler.

## HTTP responses and failures

| Provider result | Default response | Handler called? |
| --- | --- | --- |
| `Allowed` | Handler response | Yes |
| `Unauthenticated` | `401 Unauthorized` | No |
| `Denied` | `403 Forbidden` | No |
| Provider error or missing configuration | Generic `500 Internal Server Error` | No |

Provider errors are not included in HTTP responses. The application can customize each response with `PermissionConfig::on_unauthenticated`, `on_denied`, and `on_provider_error`; each callback receives the current `HttpRequest` and returns an `HttpResponse`. The provider error callback receives no internal error details, so applications can avoid exposing sensitive authorization information.

## API and compatibility

- The crate targets Actix Web 4 and stable Rust (edition 2024).
- `PermissionProvider::authorize` is asynchronous and receives the request, validated permission names, and the selected `PermissionMode`.
- `Permission::new` rejects empty and whitespace-only names. Other naming conventions are application-specific.
- `#[permissions]` supports async free functions with simple identifier parameters and a return type implementing Actix Web's `Responder`. Receiver arguments, destructured parameter patterns, and synchronous functions are rejected at compile time.
- The attribute currently generates a wrapper that returns `HttpResponse`, so the function item has a generated Actix-compatible signature. Direct calls to the original handler function are not the intended integration path; register it as an Actix handler.
- Place `#[permissions]` outside an Actix route attribute, as in the example above. Route attributes are covered by integration tests.
- Authorization data is request-scoped; the library uses no mutable global state.

## Examples and checks

Run the examples with:

```text
cargo run --example basic
cargo run --example custom_provider
```

Run the test suite, formatter, and linter with:

```text
cargo test --workspace
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
```