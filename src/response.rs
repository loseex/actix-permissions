use actix_web::HttpResponse;

pub(crate) fn unauthenticated() -> HttpResponse {
    HttpResponse::Unauthorized().finish()
}

pub(crate) fn denied() -> HttpResponse {
    HttpResponse::Forbidden().finish()
}

pub(crate) fn internal_error() -> HttpResponse {
    HttpResponse::InternalServerError().finish()
}
