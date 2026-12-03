extern crate openssl;

#[macro_use]
extern crate diesel;
extern crate rocket;
extern crate rocket_cors;

use std::error::Error;
use rocket::http::{Method, Status};

use rocket::fs::{ FileServer, relative };
use rocket::{catch, catchers, get, routes, Build, Request, Rocket};
use rocket::serde::json::Json;
use rocket_cors::{AllowedHeaders, AllowedOrigins};

use diesel::pg::Pg;
use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};
use backend_api::{ DbConn, ApiError, establish_connection, reviews, listings, posts, videos, contact, buyers, sellers, auth, admin, uploads };

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!(); 

#[get("/")]
fn index() -> &'static str {
    "Hello, world!"
}

#[catch(401)]
fn unauthorized(_req: &Request) -> Json<ApiError> {
    Json(ApiError { details: "Not logged in.".to_string() })
}

#[catch(404)]
fn not_found(_req: &Request) -> Json<ApiError> {
    Json(ApiError { details: "Not found.".to_string() })
}

#[catch(413)]
fn payload_too_large(_req: &Request) -> Json<ApiError> {
    Json(ApiError { details: "That file is too large (max 10 MB).".to_string() })
}

#[catch(422)]
fn unprocessable_entity(_req: &Request) -> Json<ApiError> {
    Json(ApiError { details: "Some fields are missing or invalid.".to_string() })
}

/// Keeps every remaining error (400, 415, 500, ...) in the same JSON shape the
/// admin panel expects, instead of Rocket's HTML error page.
#[catch(default)]
fn default_catcher(status: Status, _req: &Request) -> Json<ApiError> {
    Json(ApiError { details: status.reason().unwrap_or("Something went wrong.").to_string() })
}

fn run_migrations(connection: &mut impl MigrationHarness<Pg>) -> Result<(), Box<dyn Error + Send + Sync + 'static>> {
    // This will run the necessary migrations.
    connection.run_pending_migrations(MIGRATIONS)?;

    Ok(())
}

fn make_rocket() -> Rocket<Build> {
    rocket::build()
        .attach(DbConn::fairing())
        .mount("/", FileServer::from(relative!("static")))
        .mount("/", routes![index])
        .mount("/reviews", routes![reviews::get, reviews::get_all, reviews::new, reviews::publish, reviews::destroy])
        .mount("/listings", routes![listings::get, listings::get_all])
        .mount("/posts", routes![posts::get, posts::get_all, posts::new, posts::destroy])
        .mount("/videos", routes![videos::get, videos::get_all, videos::new, videos::destroy])
        .mount("/contact", routes![contact::get, contact::get_all, contact::new, contact::destroy])
        .mount("/buyers", routes![buyers::get, buyers::get_all, buyers::new, buyers::destroy])
        .mount("/sellers", routes![sellers::get, sellers::get_all, sellers::new, sellers::destroy])
        .mount("/auth", routes![auth::login, auth::logout, auth::me])
        .mount("/admin", routes![
            admin::inbox,
            admin::stats,
            reviews::admin_list,
            reviews::admin_update,
            uploads::upload
        ])
        .manage(auth::LoginThrottle::default())
        .register("/", catchers![unauthorized, not_found, payload_too_large, unprocessable_entity, default_catcher])
}

#[rocket::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // `api hash-password` reads a password from stdin and prints the argon2 hash
    // to store in the ADMIN_PASSWORD_HASH secret.
    if std::env::args().nth(1).as_deref() == Some("hash-password") {
        let mut password = String::new();
        eprint!("Admin password: ");
        std::io::stdin().read_line(&mut password)?;
        let password = password.trim_end_matches(&['\r', '\n'][..]);
        if password.len() < 12 {
            eprintln!("Please use at least 12 characters.");
            std::process::exit(1);
        }
        println!("{}", auth::hash_password(password));
        return Ok(());
    }


    let connection = &mut establish_connection();
    // Each migration runs in its own transaction, so a failure leaves the schema at the
    // previous version, which this binary's queries don't match. Stop with a clear
    // error (the container restarts and `docker-compose logs api` shows why) instead
    // of serving requests against the wrong schema.
    if let Err(e) = run_migrations(connection) {
        eprintln!("[startup] database migration failed: {}", e);
        std::process::exit(1);
    }

    let allowed_origins = AllowedOrigins::some_exact(&[
        "http://localhost:5173",
        "https://hqproperties.ca",
        "https://www.hqproperties.ca",
        "http://localhost:5174",
        "https://admin.hqproperties.ca"
    ]);

    let cors = rocket_cors::CorsOptions {
        allowed_origins,
        allowed_methods: vec![
            Method::Get,
            Method::Post,
            Method::Put,
            Method::Patch,
            Method::Delete
        ].into_iter().map(From::from).collect(),
        allowed_headers: AllowedHeaders::some(&["Authorization", "Accept", "Content-Type"]),
        allow_credentials: true,
        ..Default::default()
    }
    .to_cors()?;

    make_rocket()
        .attach(cors)
        .launch()
        .await?;
        
    Ok(())
}

#[cfg(test)]
mod tests;

