//! Email alerts for new form submissions.
//!
//! Configured via env vars (all optional; when any is missing, alerts are skipped):
//!   SMTP_HOST      e.g. smtp.gmail.com (implicit TLS on port 465)
//!   SMTP_USER      login, also used as the From address unless SMTP_FROM is set
//!   SMTP_PASSWORD  read from a Docker secret by entrypoint.sh
//!   NOTIFY_TO      comma-separated recipient list
//!   ADMIN_URL      link included in emails (default https://admin.hqproperties.ca)

use std::env;

use lettre::message::header::ContentType;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

pub fn admin_url(path: &str) -> String {
    let base = env::var("ADMIN_URL").unwrap_or_else(|_| "https://admin.hqproperties.ca".to_string());
    format!("{}{}", base.trim_end_matches('/'), path)
}

struct SmtpConfig {
    host: String,
    user: String,
    password: String,
    from: String,
    to: Vec<String>,
}

fn config() -> Option<SmtpConfig> {
    let host = env::var("SMTP_HOST").ok().filter(|v| !v.is_empty())?;
    let user = env::var("SMTP_USER").ok().filter(|v| !v.is_empty())?;
    let password = env::var("SMTP_PASSWORD").ok().filter(|v| !v.is_empty())?;
    let to: Vec<String> = env::var("NOTIFY_TO")
        .ok()?
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if to.is_empty() {
        return None;
    }
    let from = env::var("SMTP_FROM").unwrap_or_else(|_| user.clone());
    Some(SmtpConfig { host, user, password: password.trim().to_string(), from, to })
}

async fn send_inner(cfg: SmtpConfig, subject: String, body: String) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut builder = Message::builder()
        .from(format!("HQ Properties Website <{}>", cfg.from).parse()?)
        .subject(subject)
        .header(ContentType::TEXT_PLAIN);
    for to in &cfg.to {
        builder = builder.to(to.parse()?);
    }
    let email = builder.body(body)?;

    let mailer = AsyncSmtpTransport::<Tokio1Executor>::relay(&cfg.host)?
        .credentials(Credentials::new(cfg.user, cfg.password))
        .build();
    mailer.send(email).await?;
    Ok(())
}

/// Sends an alert email in the background. Never blocks or fails the caller.
pub fn send(subject: String, body: String) {
    let Some(cfg) = config() else { return };
    rocket::tokio::spawn(async move {
        if let Err(e) = send_inner(cfg, subject.clone(), body).await {
            eprintln!("[notify] failed to send \"{}\": {}", subject, e);
        }
    });
}

/// Formats "Label: value" lines, skipping empty values.
pub fn fields(rows: &[(&str, Option<&str>)]) -> String {
    rows.iter()
        .filter_map(|(label, value)| match value {
            Some(v) if !v.trim().is_empty() => Some(format!("{}: {}", label, v.trim())),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}
