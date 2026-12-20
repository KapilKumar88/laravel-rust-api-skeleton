use laravel::config::mail::{Mail, MailerConfig};
use laravel::config::{self, Env, Section};

#[config::section]
fn mail(env: &Env) -> Mail {
    let mut mail = Mail::from_env(env);

    mail.add_mailer("smtp", MailerConfig::custom("smtp"));

    mail
}

/// The server that the `smtp` mailer sends through.
#[derive(Debug, Clone, Section)]
pub struct SmtpSettings {
    #[env("MAIL_HOST", default = "127.0.0.1")]
    pub host: String,
    #[env("MAIL_PORT", default = 1025)]
    pub port: u16,
    /// `smtp` upgrades with STARTTLS; `smtps` uses TLS from the start.
    #[env("MAIL_SCHEME", default = "smtp")]
    pub scheme: String,
    #[env("MAIL_USERNAME")]
    pub username: Option<String>,
    #[env("MAIL_PASSWORD")]
    pub password: Option<String>,
}
