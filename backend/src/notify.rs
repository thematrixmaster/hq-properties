//! Email alerts for new inbox submissions (contact form, buyer and seller
//! guides). Testimonials deliberately do not send mail: they are not
//! time-sensitive and the admin sidebar already badges the pending count.
//!
//! Configured via env vars (all optional; when any is missing, alerts are skipped):
//!   SMTP_HOST      e.g. smtp.resend.com (implicit TLS on port 465)
//!   SMTP_USER      login, also used as the From address unless SMTP_FROM is set
//!   SMTP_PASSWORD  read from a Docker secret by entrypoint.sh
//!   SMTP_FROM      From address; REQUIRED when SMTP_USER is not an email
//!                  address, as with Resend (user "resend") or Brevo
//!   NOTIFY_TO      comma-separated recipient list (at most MAX_RECIPIENTS)
//!   ADMIN_URL      link included in emails (default https://admin.hqproperties.ca)

use std::env;

use lettre::message::header::ContentType;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

/// A typo such as a stray comma shouldn't quietly fan an alert out to a crowd,
/// so the recipient list is capped rather than trusted.
const MAX_RECIPIENTS: usize = 5;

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
    let mut to: Vec<String> = env::var("NOTIFY_TO")
        .ok()?
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if to.is_empty() {
        return None;
    }
    if to.len() > MAX_RECIPIENTS {
        eprintln!(
            "[notify] NOTIFY_TO lists {} recipients; only the first {} will be used.",
            to.len(),
            MAX_RECIPIENTS
        );
        to.truncate(MAX_RECIPIENTS);
    }
    // Relay services use a plain login ("resend", an API key id) rather than an
    // address, so falling back to SMTP_USER would build an unparseable From
    // header and every send would fail with a confusing error. Say so instead.
    let from = env::var("SMTP_FROM").unwrap_or_else(|_| user.clone());
    if !from.contains('@') {
        eprintln!(
            "[notify] SMTP_FROM must be set to an email address: SMTP_USER is \"{}\", which is a \
             login rather than an address. Email alerts are disabled.",
            user
        );
        return None;
    }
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
