use actix_web::{get, Responder, HttpResponse, HttpServer, App};
use actix_files::Files;
use std::path::Path;

#[get("/hello")]
async fn hello() -> impl Responder {
    HttpResponse::Ok().body("Hello, World")
}

fn index() -> Files {
    Files::new("/", "./public").index_file("index.html").path_filter(|path, _| 
        ["", "index.html"].iter().any(|p| path == Path::new(p))
    )
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .service(hello)
            .service(index())
    })
    .bind(("127.0.0.1", 8080))?
    .run().await
}
