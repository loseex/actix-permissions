use actix_permissions::permissions;

#[permissions("tenant.read", mode = "all", mode = "any")]
async fn duplicate_mode() -> actix_web::HttpResponse {
    actix_web::HttpResponse::Ok().finish()
}

fn main() {}