use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::config::Config;
use crate::control::Control;
use crate::language::{Language, tr};
use crate::{sensors, status};

/// Everything the GNOME extension shows, already worded in the owner's language.
#[derive(Debug, PartialEq, Serialize)]
struct Panel {
    /// An SVG image.
    mascot: String,
    title: String,
    details: Vec<String>,
    address: String,
    open_label: String,
    pause_label: String,
    is_paused: bool,
}

/// The page as visitors see it now, according to the server.
#[derive(Deserialize)]
struct Page {
    name: String,
    status: String,
    mascot: String,
    viewers: usize,
    address: String,
}

#[cfg(target_os = "linux")]
/// Shows the current page in GNOME's top bar, when the extension is there.
pub fn show(control: &Control, config: &Config, highlights: Vec<String>) -> Result<()> {
    // Without the extension there is no need to bother the server...
    sensors::focused_app()?;

    let language = if Language::is_indonesian() { "id" } else { "en" };
    let page = status::ask_server(config, &format!("/api/panel?lang={language}"))?;

    sensors::show_panel(&serde_json::to_string(&Panel::new(control, highlights, page))?)
}

impl Panel {
    fn new(control: &Control, mut details: Vec<String>, page: Page) -> Self {
        details.push(status::describe_viewers(control, page.viewers));

        Self {
            mascot: page.mascot,
            title: format!("{} · {}", page.name, page.status),
            details,
            address: page.address,
            open_label: tr!("Open the page", "Buka halaman"),
            pause_label: if control.paused {
                tr!("Resume sharing", "Lanjut berbagi")
            } else {
                tr!("Pause sharing", "Jeda berbagi")
            },
            is_paused: control.paused,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page() -> Page {
        Page {
            name: "Budi".into(),
            status: "offline".into(),
            mascot: "<svg/>".into(),
            viewers: 2,
            address: "https://status.example.com".into(),
        }
    }

    #[test]
    fn a_paused_panel_offers_to_resume() {
        let mut control = Control::default();
        let panel = Panel::new(&control, vec!["♪ Resonance".into()], page());
        assert_eq!(panel.title, "Budi · offline");
        assert_eq!(panel.details, ["♪ Resonance", "2 watching (private, not shown)"]);
        assert_eq!(panel.pause_label, "Pause sharing");

        control.paused = true;
        let panel = Panel::new(&control, Vec::new(), page());
        assert_eq!(panel.pause_label, "Resume sharing");
        assert!(panel.is_paused);
    }
}
