use diesel::prelude::*;
use diesel::result::QueryResult;

use chrono::NaiveDateTime;

use crate::schema::reviews;
use crate::schema::reviews::dsl::reviews as all_reviews;

use rocket::{get, post, put, patch, delete};
use rocket::http::Status;
use rocket::serde::{json::Json, Serialize, Deserialize};
use rocket::response::status::{Created, NoContent, NotFound};

use super::{DbConn, ApiError};
use crate::auth::Admin;
use crate::notify;

#[derive(Queryable, Selectable, Serialize, Deserialize)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = reviews)]
pub struct Review {
    pub id: i32,
    pub first_name: String,
    pub last_name: String,
    pub body: String,
    pub anonymous: bool,
    pub published: bool,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Insertable, Serialize, Deserialize)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = reviews)]
pub struct NewReview {
    pub first_name: String,
    pub last_name: String,
    pub body: String,
    pub anonymous: bool,
}

/// Full edit of a review from the admin panel (also used to approve/unpublish).
#[derive(AsChangeset, Serialize, Deserialize)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = reviews)]
pub struct ReviewChangeset {
    pub first_name: String,
    pub last_name: String,
    pub body: String,
    pub anonymous: bool,
    pub published: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(crate = "rocket::serde")]
pub struct ReviewReturnPayload {
    pub data: Vec<Review>,
    pub size: i64,
}

impl Review {
    pub async fn get_with_id(id: i32, conn: &DbConn) -> QueryResult<Review> {
        conn.run(move |c| {
            all_reviews.find(id)
                .first::<Review>(c)
        }).await
    }

    /// Counts reviews; `publ = None` counts all of them.
    pub async fn get_size(publ: Option<bool>, conn: &DbConn) -> QueryResult<i64> {
        conn.run(move |c| {
            let mut query = all_reviews.into_boxed();
            if let Some(p) = publ {
                query = query.filter(reviews::published.eq(p));
            }
            query.count().get_result::<i64>(c)
        }).await
    }

    /// Lists reviews newest first; `publ = None` lists all of them.
    pub async fn get_all(
        limit: Option<u8>,
        offset: Option<u32>,
        publ: Option<bool>,
        conn: &DbConn
    ) -> QueryResult<Vec<Review>>
    {
        conn.run(move |c| {
            let mut query = all_reviews.into_boxed();
            if let Some(p) = publ {
                query = query.filter(reviews::published.eq(p));
            }
            query
                .order(reviews::created_at.desc())
                .limit(limit.unwrap_or(8).into())
                .offset(offset.unwrap_or(0).into())
                .load::<Review>(c)
        }).await
    }

    pub async fn insert(review: NewReview, conn: &DbConn) -> QueryResult<Review> {
        conn.run(move |c| {
            diesel::insert_into(all_reviews)
                .values(&review)
                .get_result(c)
        }).await
    }

    pub async fn publish_with_id(id: i32, conn: &DbConn) -> QueryResult<Review> {
        conn.run(move |c| {
            diesel::update(all_reviews.find(id))
                .set((reviews::published.eq(true), reviews::updated_at.eq(diesel::dsl::now)))
                .get_result(c)
        }).await
    }

    pub async fn update_with_id(id: i32, changes: ReviewChangeset, conn: &DbConn) -> QueryResult<Review> {
        conn.run(move |c| {
            diesel::update(all_reviews.find(id))
                .set((&changes, reviews::updated_at.eq(diesel::dsl::now)))
                .get_result(c)
        }).await
    }

    pub async fn delete_with_id(id: i32, conn: &DbConn) -> QueryResult<usize> {
        conn.run(move |c| {
            diesel::delete(all_reviews)
                .filter(reviews::id.eq(id))
                .execute(c)
        }).await
    }

    pub async fn delete_all(conn: &DbConn) -> QueryResult<usize> {
        conn.run(|c| diesel::delete(all_reviews).execute(c)).await
    }
}

fn not_found(details: impl ToString) -> NotFound<Json<ApiError>> {
    NotFound(Json(ApiError { details: details.to_string() }))
}

/// Public: only published reviews are visible unless an admin is logged in.
#[get("/<id>")]
pub async fn get(conn: DbConn, id: i32, admin: Option<Admin>) -> Result<Json<Review>, NotFound<Json<ApiError>>> {
    let review = Review::get_with_id(id, &conn).await.map_err(not_found)?;
    if !review.published && admin.is_none() {
        return Err(not_found("Record not found"));
    }
    Ok(Json(review))
}

/// Public: lists published reviews. `published=false` is honoured only for admins.
#[get("/?<limit>&<offset>&<published>")]
pub async fn get_all(
    conn: DbConn,
    limit: Option<u8>,
    offset: Option<u32>,
    published: Option<bool>,
    admin: Option<Admin>,
) -> Result<Json<ReviewReturnPayload>, Json<ApiError>>
{
    let published = if admin.is_some() { published.unwrap_or(true) } else { true };

    let size = Review::get_size(Some(published), &conn)
        .await
        .map_err(|e| Json(ApiError { details: e.to_string() }))?;

    let data = Review::get_all(limit, offset, Some(published), &conn)
        .await
        .map_err(|e| Json(ApiError { details: e.to_string() }))?;

    Ok(Json(ReviewReturnPayload { data, size }))
}

/// Public: submit a testimonial. It starts unpublished and the owner is emailed.
#[post("/", format = "json", data = "<review>")]
pub async fn new(conn: DbConn, review: Json<NewReview>) -> Result<Created<Json<Review>>, Json<ApiError>> {
    let mut review = review.into_inner();
    review.first_name = review.first_name.trim().to_string();
    review.last_name = review.last_name.trim().to_string();
    review.body = review.body.trim().to_string();

    let created = Review::insert(review, &conn)
        .await
        .map_err(|e| Json(ApiError { details: e.to_string() }))?;

    notify::send(
        format!("New testimonial from {} {} (awaiting approval)", created.first_name, created.last_name),
        format!(
            "A new testimonial was submitted on hqproperties.ca. It will not appear on the website until you approve it.\n\n{}\n\n{}\n\nReview it: {}\n",
            notify::fields(&[
                ("Name", Some(format!("{} {}", created.first_name, created.last_name).as_str())),
                ("Show as anonymous", Some(if created.anonymous { "yes" } else { "no" })),
            ]),
            created.body,
            notify::admin_url("/reviews"),
        ),
    );

    Ok(Created::new("/").body(Json(created)))
}

#[patch("/<id>")]
pub async fn publish(_admin: Admin, conn: DbConn, id: i32) -> Result<Json<Review>, NotFound<Json<ApiError>>> {
    Review::publish_with_id(id, &conn)
        .await
        .map(Json)
        .map_err(not_found)
}

#[delete("/<id>")]
pub async fn destroy(_admin: Admin, conn: DbConn, id: i32) -> Result<NoContent, NotFound<Json<ApiError>>> {
    Review::delete_with_id(id, &conn)
        .await
        .map(|_| NoContent)
        .map_err(not_found)
}

/// Admin: list reviews by status: `pending`, `published` or `all` (default).
#[get("/reviews?<status>&<limit>&<offset>")]
pub async fn admin_list(
    _admin: Admin,
    conn: DbConn,
    status: Option<&str>,
    limit: Option<u8>,
    offset: Option<u32>,
) -> Result<Json<ReviewReturnPayload>, (Status, Json<ApiError>)> {
    let publ = match status {
        Some("pending") => Some(false),
        Some("published") => Some(true),
        None | Some("all") => None,
        Some(other) => {
            return Err((Status::BadRequest, Json(ApiError { details: format!("unknown status '{}'", other) })))
        }
    };

    let db_err = |e: diesel::result::Error| (Status::InternalServerError, Json(ApiError { details: e.to_string() }));
    let size = Review::get_size(publ, &conn).await.map_err(db_err)?;
    let data = Review::get_all(limit, offset, publ, &conn).await.map_err(db_err)?;
    Ok(Json(ReviewReturnPayload { data, size }))
}

/// Admin: edit a review's text/name/anonymity and set whether it is published.
#[put("/reviews/<id>", format = "json", data = "<changes>")]
pub async fn admin_update(
    _admin: Admin,
    conn: DbConn,
    id: i32,
    changes: Json<ReviewChangeset>,
) -> Result<Json<Review>, (Status, Json<ApiError>)> {
    let mut changes = changes.into_inner();
    changes.first_name = changes.first_name.trim().to_string();
    changes.last_name = changes.last_name.trim().to_string();
    changes.body = changes.body.trim().to_string();
    if changes.first_name.is_empty() || changes.body.is_empty() {
        return Err((Status::UnprocessableEntity, Json(ApiError { details: "First name and testimonial text are required.".into() })));
    }

    Review::update_with_id(id, changes, &conn)
        .await
        .map(Json)
        .map_err(|e| match e {
            diesel::result::Error::NotFound => (Status::NotFound, Json(ApiError { details: e.to_string() })),
            _ => (Status::InternalServerError, Json(ApiError { details: e.to_string() })),
        })
}
