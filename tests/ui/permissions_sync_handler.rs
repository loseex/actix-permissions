use actix_permissions::permissions;

#[permissions("tenant.read")]
fn sync_handler() -> actix_web::HttpResponse {
    actix_web::HttpResponse::Ok().finish()
}

fn main() {}