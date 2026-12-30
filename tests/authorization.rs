use std::sync::atomic::{AtomicUsize, Ordering};

use actix_permissions::{
    AccessDecision, Permission, PermissionConfig, PermissionMode, PermissionProvider,
    ProviderError, authorize_request,
};
use actix_web::{App, HttpRequest, HttpResponse, test, web};
use async_trait::async_trait;

#[derive(Clone, Copy)]
struct StaticProvider(Result<AccessDecision, ProviderError>);

#[async_trait(?Send)]
impl PermissionProvider for StaticProvider {
    async fn authorize(
        &self,
        _request: &HttpRequest,
        _permissions: &[Permission],
        _mode: PermissionMode,
    ) -> Result<AccessDecision, ProviderError> {
        self.0
    }
}

async fn protected(request: HttpRequest, calls: web::Data<AtomicUsize>) -> HttpResponse {
    let required = [Permission::new("tenant.read").unwrap()];
    if let Err(response) = authorize_request(&request, &required, PermissionMode::default()).await {
        return *response;
    }

    calls.fetch_add(1, Ordering::SeqCst);
    HttpResponse::Ok().finish()
}

fn calls() -> web::Data<AtomicUsize> {
    web::Data::new(AtomicUsize::new(0))
}

#[actix_web::test]
async fn missing_configuration_fails_closed_before_handler_execution() {
    let calls = calls();
    let app = test::init_service(
        App::new()
            .app_data(calls.clone())
            .route("/", web::get().to(protected)),
    )
    .await;

    let response = test::call_service(&app, test::TestRequest::get().uri("/").to_request()).await;

    assert_eq!(
        response.status(),
        actix_web::http::StatusCode::INTERNAL_SERVER_ERROR
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[actix_web::test]
async fn allowed_request_reaches_handler() {
    let calls = calls();
    let config = web::Data::new(PermissionConfig::new(StaticProvider(Ok(
        AccessDecision::Allowed,
    ))));
    let app = test::init_service(
        App::new()
            .app_data(config)
            .app_data(calls.clone())
            .route("/", web::get().to(protected)),
    )
    .await;

    let response = test::call_service(&app, test::TestRequest::get().uri("/").to_request()).await;

    assert_eq!(response.status(), actix_web::http::StatusCode::OK);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[actix_web::test]
async fn unauthenticated_and_denied_requests_do_not_reach_handler() {
    for (decision, expected_status) in [
        (
            AccessDecision::Unauthenticated,
            actix_web::http::StatusCode::UNAUTHORIZED,
        ),
        (
            AccessDecision::Denied,
            actix_web::http::StatusCode::FORBIDDEN,
        ),
    ] {
        let calls = calls();
        let config = web::Data::new(PermissionConfig::new(StaticProvider(Ok(decision))));
        let app = test::init_service(
            App::new()
                .app_data(config)
                .app_data(calls.clone())
                .route("/", web::get().to(protected)),
        )
        .await;

        let response =
            test::call_service(&app, test::TestRequest::get().uri("/").to_request()).await;

        assert_eq!(response.status(), expected_status);
        assert_eq!(calls.load(Ordering::SeqCst), 0);
    }
}

#[actix_web::test]
async fn provider_error_uses_custom_generic_response_without_running_handler() {
    let calls = calls();
    let config = web::Data::new(
        PermissionConfig::new(StaticProvider(Err(ProviderError::new())))
            .on_provider_error(|_| HttpResponse::ServiceUnavailable().finish()),
    );
    let app = test::init_service(
        App::new()
            .app_data(config)
            .app_data(calls.clone())
            .route("/", web::get().to(protected)),
    )
    .await;

    let response = test::call_service(&app, test::TestRequest::get().uri("/").to_request()).await;

    assert_eq!(
        response.status(),
        actix_web::http::StatusCode::SERVICE_UNAVAILABLE
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[actix_web::test]
async fn custom_denial_response_is_used() {
    let calls = calls();
    let config = web::Data::new(
        PermissionConfig::new(StaticProvider(Ok(AccessDecision::Denied)))
            .on_denied(|_| HttpResponse::build(actix_web::http::StatusCode::IM_A_TEAPOT).finish()),
    );
    let app = test::init_service(
        App::new()
            .app_data(config)
            .app_data(calls.clone())
            .route("/", web::get().to(protected)),
    )
    .await;

    let response = test::call_service(&app, test::TestRequest::get().uri("/").to_request()).await;

    assert_eq!(response.status(), actix_web::http::StatusCode::IM_A_TEAPOT);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}
