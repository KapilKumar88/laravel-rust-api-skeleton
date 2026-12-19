use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct ApiTokenSettings {
    /// How long a token works, in minutes. The default is 30 days.
    #[env("API_TOKEN_EXPIRATION", default = 43200)]
    pub expiration_minutes: i64,
}
