use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};

use actix_permissions::{
    AccessDecision, Permission, PermissionConfig, PermissionMode, PermissionProvider,
    ProviderError, permissions,
};
use actix_web::{App, HttpRequest, HttpResponse, Scope, test, web};
use async_trait::async_trait;

type Observation = (Vec<String>, PermissionMode);
type Observations = Arc<Mutex<Vec<Observation>>>;

#[derive(Clone)]
struct RecordingProvider {
    decision: AccessDecision,
    observations: Observations,
}

#[async_trait(?Send)]
impl PermissionProvider for RecordingProvider {
    async fn authorize(
        &self,
        _request: &HttpRequest,
        permissions: &[Permission],
        mode: PermissionMode,
    ) -> Result<AccessDecision, ProviderError> {
        self.observations.lock().unwrap().push((
            permissions
                .iter()
                .map(|permission| permission.as_str().to_owned())
                .collect(),
            mode,
        ));
        Ok(self.decision)
    }
}

#[permissions("tenant.read", "tenant.update")]
async fn protected(calls: web::Data<AtomicUsize>) -> HttpResponse {
    calls.fetch_add(1, Ordering::SeqCst);
    HttpResponse::Ok().finish()
}

#[permissions("tenant.read", "tenant.list", mode = "any")]
async fn any_permission() -> HttpResponse {
    HttpResponse::Ok().finish()
}

#[permissions("tenant.read")]
#[actix_web::get("/annotated")]
async fn annotated_route() -> HttpResponse {
    HttpResponse::Accepted().finish()
}

fn provider(decision: AccessDecision) -> (RecordingProvider, Observations) {
    let observations = Arc::new(Mutex::new(Vec::new()));
    (
        RecordingProvider {
            decision,
            observations: observations.clone(),
        },
        observations,
    )
}

#[actix_web::test]
async fn attribute_wrapper_checks_access_before_calling_handler() {
    let (provider, observations) = provider(AccessDecision::Allowed);
    let calls = web::Data::new(AtomicUsize::new(0));
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(PermissionConfig::new(provider)))
            .app_data(calls.clone())
            .route("/", web::get().to(protected)),
    )
    .await;

    let response = test::call_service(&app, test::TestRequest::get().uri("/").to_request()).await;

    assert_eq!(response.status(), actix_web::http::StatusCode::OK);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(
        *observations.lock().unwrap(),
        vec![(
            vec!["tenant.read".to_owned(), "tenant.update".to_owned()],
            PermissionMode::All,
        )]
    );
}

#[actix_web::test]
async fn any_mode_is_passed_to_provider_without_changing_handler_signature() {
    let (provider, observations) = provider(AccessDecision::Allowed);
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(PermissionConfig::new(provider)))
            .route("/", web::get().to(any_permission)),
    )
    .await;

    let response = test::call_service(&app, test::TestRequest::get().uri("/").to_request()).await;

    assert_eq!(response.status(), actix_web::http::StatusCode::OK);
    assert_eq!(
        *observations.lock().unwrap(),
        vec![(
            vec!["tenant.read".to_owned(), "tenant.list".to_owned()],
            PermissionMode::Any,
        )]
    );
}

#[actix_web::test]
async fn permissions_composes_with_actix_route_attribute() {
    let (provider, observations) = provider(AccessDecision::Allowed);
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(PermissionConfig::new(provider)))
            .service(annotated_route),
    )
    .await;

    let response = test::call_service(
        &app,
        test::TestRequest::get().uri("/annotated").to_request(),
    )
    .await;

    assert_eq!(response.status(), actix_web::http::StatusCode::ACCEPTED);
    assert_eq!(
        *observations.lock().unwrap(),
        vec![(vec!["tenant.read".to_owned()], PermissionMode::All)]
    );
}

#[actix_web::test]
async fn scope_configuration_overrides_application_configuration() {
    let (global_provider, global_observations) = provider(AccessDecision::Denied);
    let (scope_provider, scope_observations) = provider(AccessDecision::Allowed);
    let calls = web::Data::new(AtomicUsize::new(0));
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(PermissionConfig::new(global_provider)))
            .app_data(calls.clone())
            .route("/global", web::get().to(protected))
            .service(
                Scope::new("/scope")
                    .app_data(web::Data::new(PermissionConfig::new(scope_provider)))
                    .route("", web::get().to(protected)),
            ),
    )
    .await;

    let global_response =
        test::call_service(&app, test::TestRequest::get().uri("/global").to_request()).await;
    let scope_response =
        test::call_service(&app, test::TestRequest::get().uri("/scope").to_request()).await;

    assert_eq!(
        global_response.status(),
        actix_web::http::StatusCode::FORBIDDEN
    );
    assert_eq!(scope_response.status(), actix_web::http::StatusCode::OK);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(global_observations.lock().unwrap().len(), 1);
    assert_eq!(scope_observations.lock().unwrap().len(), 1);
}
