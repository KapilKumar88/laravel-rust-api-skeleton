//! The SMTP mail transport, which the framework doesn't include.

use laravel::mail::{Email, SentMessage, Transport};
use lettre::address::Envelope;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{Address, AsyncSmtpTransport, AsyncTransport, Tokio1Executor};

use crate::config::mail::SmtpSettings;

pub struct SmtpTransport {
    client: AsyncSmtpTransport<Tokio1Executor>,
}

impl SmtpTransport {
    pub fn new(settings: &SmtpSettings) -> laravel::Result<Self> {
        let SmtpSettings {
            host,
            port,
            scheme,
            username,
            password,
        } = settings;
        let username = username.as_deref().filter(|username| !username.is_empty());

        // A password must never cross the network unencrypted, so only anonymous mail may skip TLS.
        let tls = match (scheme.as_str(), username) {
            ("smtps", _) => "",
            (_, Some(_)) => "?tls=required",
            (_, None) => "?tls=opportunistic",
        };
        let mut client = AsyncSmtpTransport::<Tokio1Executor>::from_url(&format!("{scheme}://{host}:{port}{tls}"))?;

        if let Some(username) = username {
            let password = password.clone().unwrap_or_default();
            client = client.credentials(Credentials::new(username.to_owned(), password));
        }

        Ok(Self { client: client.build() })
    }
}

impl Transport for SmtpTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let recipients = [email.to(), email.cc(), email.bcc()]
            .concat()
            .iter()
            .map(|recipient| recipient.email().parse::<Address>())
            .collect::<Result<Vec<_>, _>>()?;
        let envelope = Envelope::new(Some(email.from().email().parse()?), recipients)?;

        self.client.send_raw(&envelope, &email.to_mime().await?).await?;

        Ok(SentMessage::new(email.id()))
    }
}
