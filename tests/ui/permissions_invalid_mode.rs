use actix_permissions::permissions;

#[permissions("tenant.read", mode = "sometimes")]
async fn invalid_mode() -> actix_web::HttpResponse {
    actix_web::HttpResponse::Ok().finish()
}

fn main() {}