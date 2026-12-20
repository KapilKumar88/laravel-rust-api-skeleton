use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct ApiTokenSettings {
    /// How long a token works, in minutes. The default is 30 days.
    #[env("API_TOKEN_EXPIRATION", default = 43200)]
    pub expiration_minutes: i64,
}

#[derive(Debug, Clone, Section)]
pub struct PasswordResetSettings {
    /// The front end that emailed reset links open.
    #[env("FRONTEND_URL", default = "http://localhost:3000")]
    pub frontend_url: String,
}
