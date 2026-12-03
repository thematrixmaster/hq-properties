use backend_api::reviews::{Review, ReviewReturnPayload};
use backend_api::DbConn;

use crate::make_rocket;
use crate::rocket;
use crate::tests::{ensure_admin_password, login_as_admin};
use rocket::http::{ContentType, Status};
use rocket::local::asynchronous::Client;

static DB_LOCK: parking_lot::Mutex<()> = parking_lot::const_mutex(());

macro_rules! run_test {
    (|$client:ident, $conn:ident| $block:expr) => ({
        let _lock = DB_LOCK.lock();
        ensure_admin_password();

        rocket::async_test(async move {
            let $client = Client::tracked(make_rocket()).await.expect("Rocket client");
            let db = DbConn::get_one($client.rocket()).await;
            let $conn = db.expect("failed to get database connection for testing");

            $block
        })
    })
}

#[test]
fn private_endpoints_require_login() {
    run_test!(|client, _conn| {
        for path in ["/contact", "/buyers", "/sellers", "/contact/1", "/admin/inbox", "/admin/stats", "/admin/reviews", "/auth/me"] {
            let res = client.get(path).dispatch().await;
            assert_eq!(res.status(), Status::Unauthorized, "GET {} should need login", path);
        }

        for path in ["/posts/1", "/videos/1", "/reviews/1", "/contact/1", "/buyers/1", "/sellers/1"] {
            let res = client.delete(path).dispatch().await;
            assert_eq!(res.status(), Status::Unauthorized, "DELETE {} should need login", path);
        }

        let res = client.post("/posts")
            .header(ContentType::JSON)
            .body("{ \"img_url\": \"x\", \"title\": \"t\", \"body\": \"b\" }")
            .dispatch()
            .await;
        assert_eq!(res.status(), Status::Unauthorized);

        let res = client.patch("/reviews/1").dispatch().await;
        assert_eq!(res.status(), Status::Unauthorized);
    })
}

#[test]
fn login_logout() {
    run_test!(|client, _conn| {
        let res = client.post("/auth/login")
            .header(ContentType::JSON)
            .body("{ \"password\": \"wrong password\" }")
            .dispatch()
            .await;
        assert_eq!(res.status(), Status::Unauthorized);
        assert_eq!(client.get("/auth/me").dispatch().await.status(), Status::Unauthorized);

        login_as_admin(&client).await;
        assert_eq!(client.get("/auth/me").dispatch().await.status(), Status::Ok);
        assert_eq!(client.get("/admin/stats").dispatch().await.status(), Status::Ok);

        client.post("/auth/logout").dispatch().await;
        assert_eq!(client.get("/auth/me").dispatch().await.status(), Status::Unauthorized);
    })
}

#[test]
fn review_moderation_flow() {
    run_test!(|client, conn| {
        Review::delete_all(&conn).await.unwrap();

        // A visitor submits a testimonial: it must not be public yet.
        let res = client.post("/reviews")
            .header(ContentType::JSON)
            .body("{ \"first_name\": \" Jane \", \"last_name\": \"D\", \"body\": \"Great agnet!\", \"anonymous\": false }")
            .dispatch()
            .await;
        assert_eq!(res.status(), Status::Created);
        let id = res.into_json::<Review>().await.unwrap().id;

        let public = client.get("/reviews?published=false").dispatch().await
            .into_json::<ReviewReturnPayload>().await.unwrap();
        assert_eq!(public.size, 0, "anonymous visitors must never see unpublished reviews");
        assert_eq!(client.get(format!("/reviews/{}", id)).dispatch().await.status(), Status::NotFound);

        // Admin sees it as pending, fixes the typo and approves it.
        login_as_admin(&client).await;
        let pending = client.get("/admin/reviews?status=pending").dispatch().await
            .into_json::<ReviewReturnPayload>().await.unwrap();
        assert_eq!(pending.size, 1);
        assert_eq!(pending.data[0].first_name, "Jane");

        let res = client.put(format!("/admin/reviews/{}", id))
            .header(ContentType::JSON)
            .body("{ \"first_name\": \"Jane\", \"last_name\": \"D\", \"body\": \"Great agent!\", \"anonymous\": true, \"published\": true }")
            .dispatch()
            .await;
        assert_eq!(res.status(), Status::Ok);

        // Now it is public, with the edits.
        client.post("/auth/logout").dispatch().await;
        let public = client.get("/reviews").dispatch().await
            .into_json::<ReviewReturnPayload>().await.unwrap();
        assert_eq!(public.size, 1);
        assert_eq!(public.data[0].body, "Great agent!");
        assert!(public.data[0].anonymous);

        // Unpublishing hides it again.
        login_as_admin(&client).await;
        client.put(format!("/admin/reviews/{}", id))
            .header(ContentType::JSON)
            .body("{ \"first_name\": \"Jane\", \"last_name\": \"D\", \"body\": \"Great agent!\", \"anonymous\": true, \"published\": false }")
            .dispatch()
            .await;
        client.post("/auth/logout").dispatch().await;
        let public = client.get("/reviews").dispatch().await
            .into_json::<ReviewReturnPayload>().await.unwrap();
        assert_eq!(public.size, 0);

        Review::delete_all(&conn).await.unwrap();
    })
}

#[test]
fn inbox_merges_all_forms() {
    run_test!(|client, _conn| {
        login_as_admin(&client).await;
        let before: rocket::serde::json::Value = client.get("/admin/inbox?limit=100").dispatch().await
            .into_json().await.unwrap();
        let before_size = before["size"].as_i64().unwrap();

        let contact = client.post("/contact")
            .header(ContentType::JSON)
            .body("{ \"name\": \"A\", \"email\": \"a@example.com\", \"phone\": \"5145550000\", \"body\": \"Hi\" }")
            .dispatch().await;
        assert_eq!(contact.status(), Status::Created);

        // The same person requesting the buyer's guide twice is no longer rejected.
        let buyer = "{ \"first_name\": \"B\", \"last_name\": \"C\", \"email\": \"repeat@example.com\", \"phone\": null, \"buy_period\": \"Undecided\", \"home_type\": \"Condo\", \"bedrooms\": \"2\", \"location\": \"Laval\", \"other\": null }";
        for _ in 0..2 {
            let res = client.post("/buyers").header(ContentType::JSON).body(buyer).dispatch().await;
            assert_eq!(res.status(), Status::Created);
        }

        let after: rocket::serde::json::Value = client.get("/admin/inbox?limit=100").dispatch().await
            .into_json().await.unwrap();
        assert_eq!(after["size"].as_i64().unwrap(), before_size + 3);
        assert_eq!(after["data"][0]["kind"], "buyer", "newest first");

        let buyers_only: rocket::serde::json::Value = client.get("/admin/inbox?kind=buyer&limit=100").dispatch().await
            .into_json().await.unwrap();
        assert!(buyers_only["data"].as_array().unwrap().iter().all(|i| i["kind"] == "buyer"));

        // Clean up what this test created.
        for item in after["data"].as_array().unwrap().iter().take(3) {
            let id = item["data"]["id"].as_i64().unwrap();
            let path = match item["kind"].as_str().unwrap() {
                "contact" => format!("/contact/{}", id),
                "buyer" => format!("/buyers/{}", id),
                _ => format!("/sellers/{}", id),
            };
            assert_eq!(client.delete(path).dispatch().await.status(), Status::NoContent);
        }
    })
}
