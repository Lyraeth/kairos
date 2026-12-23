use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Agent {
    /// The token the desktop agent sends. Updates are refused while it is unset.
    #[env("KAIROS_TOKEN")]
    pub token: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}
