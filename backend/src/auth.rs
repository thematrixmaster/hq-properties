//! Single-password admin authentication.
//!
//! The admin password is stored as an argon2 PHC hash in the `ADMIN_PASSWORD_HASH`
//! env var (populated from a Docker secret by `entrypoint.sh`). A successful login
//! sets an encrypted, HttpOnly private cookie holding the session expiry time.
//! Routes take an `Admin` request guard to require a valid session.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use argon2::{Argon2, PasswordHash, PasswordVerifier};
use chrono::Utc;

use rocket::http::{Cookie, CookieJar, SameSite, Status};
use rocket::request::{FromRequest, Outcome, Request};
use rocket::serde::json::Json;
use rocket::serde::{Deserialize, Serialize};
use rocket::{get, post, State};

use super::ApiError;

pub const SESSION_COOKIE: &str = "hq_admin";
const SESSION_DAYS: i64 = 7;

const MAX_FAILURES: u32 = 5;
const LOCKOUT: Duration = Duration::from_secs(15 * 60);

/// Request guard: succeeds only for a logged-in admin.
pub struct Admin;

#[rocket::async_trait]
impl<'r> FromRequest<'r> for Admin {
    type Error = ();

    async fn from_request(req: &'r Request<'_>) -> Outcome<Self, Self::Error> {
        let valid = req
            .cookies()
            .get_private(SESSION_COOKIE)
            .and_then(|c| c.value().parse::<i64>().ok())
            .map(|expires_at| expires_at > Utc::now().timestamp())
            .unwrap_or(false);

        if valid {
            Outcome::Success(Admin)
        } else {
            Outcome::Error((Status::Unauthorized, ()))
        }
    }
}

/// Tracks failed login attempts per client IP to slow down password guessing.
#[derive(Default)]
pub struct LoginThrottle {
    failures: Mutex<HashMap<IpAddr, (u32, Instant)>>,
}

impl LoginThrottle {
    fn is_locked(&self, ip: Option<IpAddr>) -> bool {
        let Some(ip) = ip else { return false };
        let mut map = self.failures.lock().unwrap();
        match map.get(&ip) {
            Some((count, since)) if since.elapsed() < LOCKOUT => *count >= MAX_FAILURES,
            Some(_) => {
                map.remove(&ip);
                false
            }
            None => false,
        }
    }

    fn record_failure(&self, ip: Option<IpAddr>) {
        let Some(ip) = ip else { return };
        let mut map = self.failures.lock().unwrap();
        let entry = map.entry(ip).or_insert((0, Instant::now()));
        if entry.1.elapsed() >= LOCKOUT {
            *entry = (0, Instant::now());
        }
        entry.0 += 1;
    }

    fn clear(&self, ip: Option<IpAddr>) {
        if let Some(ip) = ip {
            self.failures.lock().unwrap().remove(&ip);
        }
    }
}

/// Returns true if `password` matches the argon2 hash in `ADMIN_PASSWORD_HASH`.
pub fn verify_password(password: &str) -> bool {
    let Ok(hash) = std::env::var("ADMIN_PASSWORD_HASH") else {
        eprintln!("ADMIN_PASSWORD_HASH is not set; admin login is disabled");
        return false;
    };
    let hash = hash.trim();
    match PasswordHash::new(hash) {
        Ok(parsed) => Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok(),
        Err(e) => {
            eprintln!("ADMIN_PASSWORD_HASH is not a valid argon2 hash: {}", e);
            false
        }
    }
}

/// Hashes a password for storage in the `ADMIN_PASSWORD_HASH` secret.
pub fn hash_password(password: &str) -> String {
    use argon2::password_hash::{rand_core::OsRng, PasswordHasher, SaltString};
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .expect("failed to hash password")
        .to_string()
}

#[derive(Deserialize)]
#[serde(crate = "rocket::serde")]
pub struct LoginRequest {
    pub password: String,
}

#[derive(Serialize, Deserialize)]
#[serde(crate = "rocket::serde")]
pub struct Session {
    pub authenticated: bool,
}

type AuthError = (Status, Json<ApiError>);

fn auth_error(status: Status, details: &str) -> AuthError {
    (status, Json(ApiError { details: details.to_string() }))
}

#[post("/login", format = "json", data = "<login>")]
pub async fn login(
    login: Json<LoginRequest>,
    jar: &CookieJar<'_>,
    throttle: &State<LoginThrottle>,
    ip: Option<IpAddr>,
) -> Result<Json<Session>, AuthError> {
    if throttle.is_locked(ip) {
        return Err(auth_error(
            Status::TooManyRequests,
            "Too many failed attempts. Try again in 15 minutes.",
        ));
    }

    // argon2 verification is deliberately slow; keep it off the async workers.
    let password = login.into_inner().password;
    let ok = rocket::tokio::task::spawn_blocking(move || verify_password(&password))
        .await
        .unwrap_or(false);

    if !ok {
        throttle.record_failure(ip);
        return Err(auth_error(Status::Unauthorized, "Incorrect password."));
    }

    throttle.clear(ip);
    let expires_at = Utc::now().timestamp() + SESSION_DAYS * 24 * 60 * 60;
    let cookie = Cookie::build((SESSION_COOKIE, expires_at.to_string()))
        .path("/")
        .http_only(true)
        .secure(!cfg!(debug_assertions))
        .same_site(SameSite::Strict)
        .max_age(rocket::time::Duration::days(SESSION_DAYS));
    jar.add_private(cookie);

    Ok(Json(Session { authenticated: true }))
}

#[post("/logout")]
pub fn logout(jar: &CookieJar<'_>) -> Json<Session> {
    jar.remove_private(Cookie::build(SESSION_COOKIE).path("/"));
    Json(Session { authenticated: false })
}

#[get("/me")]
pub fn me(_admin: Admin) -> Json<Session> {
    Json(Session { authenticated: true })
}
