use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Agent {
    /// The token the desktop agent sends. Updates are refused while it is unset.
    #[env("KAIROS_TOKEN")]
    pub token: Option<String>,
}

impl Agent {
    /// Without a token nobody can send to the owner's page, so the server is only there for rooms.
    pub fn has_page(&self) -> bool {
        self.token.as_deref().is_some_and(|token| !token.is_empty())
    }
}
