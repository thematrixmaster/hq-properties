pub mod test_reviews;
pub mod test_posts;
pub mod test_videos;
pub mod test_listings;
pub mod test_filewatcher;
pub mod test_admin;

use rocket::http::{ContentType, Status};
use rocket::local::asynchronous::Client;

/// Serialises every test in this binary: all modules share one database,
/// and several of them assert on whole-table counts.
pub static DB_LOCK: parking_lot::Mutex<()> = parking_lot::const_mutex(());

pub const TEST_ADMIN_PASSWORD: &str = "correct horse battery staple";

/// Sets ADMIN_PASSWORD_HASH for the test process (once).
pub fn ensure_admin_password() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        std::env::set_var("ADMIN_PASSWORD_HASH", backend_api::auth::hash_password(TEST_ADMIN_PASSWORD));
    });
}

/// Logs the (cookie-tracking) client in as admin.
pub async fn login_as_admin(client: &Client) {
    ensure_admin_password();
    let res = client.post("/auth/login")
        .header(ContentType::JSON)
        .body(format!("{{\"password\": \"{}\"}}", TEST_ADMIN_PASSWORD))
        .dispatch()
        .await;
    assert_eq!(res.status(), Status::Ok, "admin login failed");
}
