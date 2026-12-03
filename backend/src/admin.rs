//! Admin-only endpoints mounted at `/admin`: unified inbox and dashboard stats.
//! (Review moderation lives in `reviews.rs`, uploads in `uploads.rs`.)

use chrono::NaiveDateTime;
use diesel::dsl::{now, IntervalDsl};
use diesel::prelude::*;

use rocket::get;
use rocket::http::Status;
use rocket::serde::json::Json;
use rocket::serde::Serialize;

use crate::auth::Admin;
use crate::buyers::Buyer;
use crate::contact::ContactMessage;
use crate::reviews::Review;
use crate::schema::{buyers, contact_messages, posts, sellers};
use crate::sellers::Seller;
use crate::{ApiError, DbConn};

type AdminResult<T> = Result<Json<T>, (Status, Json<ApiError>)>;

fn db_err(e: diesel::result::Error) -> (Status, Json<ApiError>) {
    (Status::InternalServerError, Json(ApiError { details: e.to_string() }))
}

/// One message in the inbox, tagged by which form it came from.
/// Serialized as `{"kind": "contact" | "buyer" | "seller", "data": {...row}}`.
#[derive(Serialize)]
#[serde(crate = "rocket::serde", tag = "kind", content = "data", rename_all = "lowercase")]
pub enum InboxItem {
    Contact(ContactMessage),
    Buyer(Buyer),
    Seller(Seller),
}

impl InboxItem {
    fn sort_key(&self) -> (NaiveDateTime, i32) {
        match self {
            InboxItem::Contact(m) => (m.created_at, m.id),
            InboxItem::Buyer(b) => (b.created_at, b.id),
            InboxItem::Seller(s) => (s.created_at, s.id),
        }
    }
}

#[derive(Serialize)]
#[serde(crate = "rocket::serde")]
pub struct InboxPayload {
    pub data: Vec<InboxItem>,
    pub size: i64,
}

/// Lists contact messages and buyer/seller guide requests, newest first.
/// `kind` filters to one source: `contact`, `buyer` or `seller` (default: all).
#[get("/inbox?<kind>&<limit>&<offset>")]
pub async fn inbox(
    _admin: Admin,
    conn: DbConn,
    kind: Option<&str>,
    limit: Option<u8>,
    offset: Option<u32>,
) -> AdminResult<InboxPayload> {
    let (want_contact, want_buyer, want_seller) = match kind {
        None | Some("all") => (true, true, true),
        Some("contact") => (true, false, false),
        Some("buyer") => (false, true, false),
        Some("seller") => (false, false, true),
        Some(other) => {
            return Err((Status::BadRequest, Json(ApiError { details: format!("unknown kind '{}'", other) })))
        }
    };

    let limit = i64::from(limit.unwrap_or(20));
    let offset = i64::from(offset.unwrap_or(0));
    // Enough rows from each source to cover this page after merging.
    let take = offset + limit;

    let (items, size) = conn
        .run(move |c| -> QueryResult<(Vec<InboxItem>, i64)> {
            let mut items = Vec::new();
            let mut size = 0;

            if want_contact {
                size += contact_messages::table.count().get_result::<i64>(c)?;
                items.extend(
                    contact_messages::table
                        .order(contact_messages::created_at.desc())
                        .limit(take)
                        .load::<ContactMessage>(c)?
                        .into_iter()
                        .map(InboxItem::Contact),
                );
            }
            if want_buyer {
                size += buyers::table.count().get_result::<i64>(c)?;
                items.extend(
                    buyers::table
                        .order(buyers::created_at.desc())
                        .limit(take)
                        .load::<Buyer>(c)?
                        .into_iter()
                        .map(InboxItem::Buyer),
                );
            }
            if want_seller {
                size += sellers::table.count().get_result::<i64>(c)?;
                items.extend(
                    sellers::table
                        .order(sellers::created_at.desc())
                        .limit(take)
                        .load::<Seller>(c)?
                        .into_iter()
                        .map(InboxItem::Seller),
                );
            }
            Ok((items, size))
        })
        .await
        .map_err(db_err)?;

    let mut items = items;
    items.sort_by(|a, b| b.sort_key().cmp(&a.sort_key()));
    let data = items
        .into_iter()
        .skip(offset as usize)
        .take(limit as usize)
        .collect();

    Ok(Json(InboxPayload { data, size }))
}

#[derive(Serialize)]
#[serde(crate = "rocket::serde")]
pub struct Stats {
    pub pending_reviews: i64,
    pub published_reviews: i64,
    pub posts: i64,
    pub inbox_total: i64,
    pub inbox_last_7_days: i64,
}

#[get("/stats")]
pub async fn stats(_admin: Admin, conn: DbConn) -> AdminResult<Stats> {
    let pending_reviews = Review::get_size(Some(false), &conn).await.map_err(db_err)?;
    let published_reviews = Review::get_size(Some(true), &conn).await.map_err(db_err)?;

    let (posts, inbox_total, inbox_last_7_days) = conn
        .run(|c| -> QueryResult<(i64, i64, i64)> {
            let posts = posts::table.count().get_result::<i64>(c)?;

            let total = contact_messages::table.count().get_result::<i64>(c)?
                + buyers::table.count().get_result::<i64>(c)?
                + sellers::table.count().get_result::<i64>(c)?;

            let recent = contact_messages::table
                .filter(contact_messages::created_at.gt(now - 7_i32.days()))
                .count()
                .get_result::<i64>(c)?
                + buyers::table
                    .filter(buyers::created_at.gt(now - 7_i32.days()))
                    .count()
                    .get_result::<i64>(c)?
                + sellers::table
                    .filter(sellers::created_at.gt(now - 7_i32.days()))
                    .count()
                    .get_result::<i64>(c)?;

            Ok((posts, total, recent))
        })
        .await
        .map_err(db_err)?;

    Ok(Json(Stats { pending_reviews, published_reviews, posts, inbox_total, inbox_last_7_days }))
}
