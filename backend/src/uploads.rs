//! Image uploads for posts. Files are saved to `static/images/<uuid>.<ext>` and
//! served by the API's FileServer at `<PUBLIC_API_URL>/images/<uuid>.<ext>`.

use std::env;
use std::path::PathBuf;

use rocket::form::Form;
use rocket::FromForm;
use rocket::fs::{relative, TempFile};
use rocket::http::Status;
use rocket::post;
use rocket::serde::json::Json;
use rocket::serde::Serialize;
use rocket::tokio::fs;
use rocket::tokio::io::AsyncReadExt;
use uuid::Uuid;

use crate::auth::Admin;
use crate::ApiError;

pub fn images_dir() -> PathBuf {
    match env::var("IMAGES_DIR") {
        Ok(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => PathBuf::from(relative!("static")).join("images"),
    }
}

pub fn public_images_url() -> String {
    let base = env::var("PUBLIC_API_URL").unwrap_or_else(|_| "https://api.hqproperties.ca".to_string());
    format!("{}/images/", base.trim_end_matches('/'))
}

/// Detects the image type from the file's magic bytes (client content-types are not trusted).
fn image_extension(head: &[u8]) -> Option<&'static str> {
    if head.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if head.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        Some("png")
    } else if head.len() >= 12 && &head[0..4] == b"RIFF" && &head[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}

/// If `url` points at an image uploaded through the admin panel, returns its path on disk.
/// Only `<uuid>.<ext>` files are considered so manually-added images are never removed.
pub fn uploaded_image_path(url: &str) -> Option<PathBuf> {
    let name = url.strip_prefix(&public_images_url())?;
    let (stem, ext) = name.rsplit_once('.')?;
    if Uuid::parse_str(stem).is_err() || !matches!(ext, "jpg" | "png" | "webp") {
        return None;
    }
    Some(images_dir().join(name))
}

#[derive(FromForm)]
pub struct Upload<'r> {
    pub file: TempFile<'r>,
}

#[derive(Serialize)]
#[serde(crate = "rocket::serde")]
pub struct UploadResult {
    pub url: String,
}

fn err(status: Status, details: impl ToString) -> (Status, Json<ApiError>) {
    (status, Json(ApiError { details: details.to_string() }))
}

#[post("/uploads", data = "<form>")]
pub async fn upload(_admin: Admin, mut form: Form<Upload<'_>>) -> Result<Json<UploadResult>, (Status, Json<ApiError>)> {
    let dir = images_dir();
    fs::create_dir_all(&dir)
        .await
        .map_err(|e| err(Status::InternalServerError, format!("cannot create image dir: {}", e)))?;

    // Persist under a temporary name first, then sniff the real type.
    let tmp = dir.join(format!(".upload-{}", Uuid::new_v4()));
    form.file
        .move_copy_to(&tmp)
        .await
        .map_err(|e| err(Status::InternalServerError, format!("cannot save upload: {}", e)))?;

    let mut head = [0u8; 12];
    let read = match fs::File::open(&tmp).await {
        Ok(mut f) => f.read(&mut head).await.unwrap_or(0),
        Err(_) => 0,
    };

    let Some(ext) = image_extension(&head[..read]) else {
        let _ = fs::remove_file(&tmp).await;
        return Err(err(Status::UnsupportedMediaType, "Only JPEG, PNG and WebP images are allowed."));
    };

    let name = format!("{}.{}", Uuid::new_v4(), ext);
    fs::rename(&tmp, dir.join(&name))
        .await
        .map_err(|e| err(Status::InternalServerError, format!("cannot save upload: {}", e)))?;

    Ok(Json(UploadResult { url: format!("{}{}", public_images_url(), name) }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_image_types() {
        assert_eq!(image_extension(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("jpg"));
        assert_eq!(image_extension(b"\x89PNG\r\n\x1a\n...."), Some("png"));
        assert_eq!(image_extension(b"RIFF\0\0\0\0WEBP"), Some("webp"));
        assert_eq!(image_extension(b"<svg xmlns="), None);
        assert_eq!(image_extension(b""), None);
    }

    #[test]
    fn only_uuid_uploads_are_deletable() {
        let base = public_images_url();
        let id = Uuid::new_v4();
        assert!(uploaded_image_path(&format!("{}{}.jpg", base, id)).is_some());
        assert!(uploaded_image_path(&format!("{}WechatIMG146.jpeg", base)).is_none());
        assert!(uploaded_image_path(&format!("{}../{}.jpg", base, id)).is_none());
        assert!(uploaded_image_path("https://example.com/x.jpg").is_none());
    }
}
