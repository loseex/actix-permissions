# Authorization Architecture

## Public contract

- `#[permissions("tenant.read")]` protects an asynchronous Actix Web handler.
- Multiple permissions use `PermissionMode::All` by default. `mode = "any"` selects `PermissionMode::Any`.
- The attribute macro generates an Actix-compatible wrapper that accepts the request, checks authorization, and only then calls the original handler. The application's handler body does not need to accept an `HttpRequest` argument.
- Applications register a `PermissionConfig` as Actix application or scope data. Scope data can override application-level configuration through Actix's normal data lookup.
- A user-supplied asynchronous `PermissionProvider` receives the `HttpRequest`, validated permissions, and mode. It is responsible for identifying the caller and evaluating the application's authorization source; the library does not trust client-supplied permission lists.

## Decisions and failure behavior

- Provider decisions distinguish `Allowed`, `Unauthenticated`, and `Denied`. They map to 2xx handler execution, HTTP 401, and HTTP 403 respectively.
- A missing configuration, provider error, or failed check never invokes the handler. Those internal failures return a generic HTTP 500 response by default and do not expose authorization details. Applications may replace denial and internal-error response builders through configuration.
- Permission checks are asynchronous and request-scoped. No mutable global authorization state is used.
- The provider abstraction is storage-agnostic and can implement JWT-claim, database, external-service, RBAC, ABAC, or custom policy checks.

## Module boundaries

- `permissions`: permission values and `All` / `Any` mode.
- `provider`: asynchronous provider contract and authorization decisions/errors.
- `config`: provider registration and customizable safe responses.
- `error`: configuration/provider failure types that do not leak internal details in HTTP responses.
- `middleware`: the request-level authorization entry point used by generated wrappers.
- `response`: default and configurable HTTP response construction.
- `actix-permissions-macros`: separate procedural-macro crate that parses and validates the attribute and generates the wrapper.

The main crate re-exports the attribute macro and exposes the runtime API. The macro crate depends only on parsing/code-generation crates and does not depend on the runtime crate, avoiding a dependency cycle.

## Supported handler shape

The macro targets asynchronous free functions used as Actix Web handlers. It preserves their arguments and attributes on the generated wrapper, supplies an additional `HttpRequest` extractor internally, and converts the handler's `Responder` result to `HttpResponse` so authorization responses and handler responses share one return type. Invalid permission syntax and unsupported handler signatures must produce compile-time diagnostics rather than silently bypassing checks.

## Validation strategy

Unit tests cover permission validation, mode selection, configuration, and failure mapping. Actix integration tests verify allowed, unauthenticated, denied, missing-configuration, and provider-error paths, including that protected handler code is not reached on failures. Macro tests cover valid and invalid syntax and supported handler signatures. Final checks include formatting, Clippy, and the complete test suite.