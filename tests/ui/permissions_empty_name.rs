use actix_permissions::permissions;

#[permissions("")]
async fn empty_permission_name() -> actix_web::HttpResponse {
    actix_web::HttpResponse::Ok().finish()
}

fn main() {}