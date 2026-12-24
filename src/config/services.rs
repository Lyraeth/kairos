use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Agent {
    /// The token the desktop agent sends. Updates are refused while it is unset.
    #[env("KAIROS_TOKEN")]
    pub token: Option<String>,
}
