use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use anyhow::Result;
use jiff::ZonedDateTime;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::config;

/// Longer gaps between two checks mean the computer slept, so they don't count.
const LONGEST_GAP: Duration = Duration::from_secs(30);

/// How long the owner has been online today. Earlier days are never kept.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct OnlineToday {
    date: Date,
    online: Duration,
}

impl OnlineToday {
    pub fn load() -> Self {
        let today = ZonedDateTime::now().date();
        let saved: Option<Self> = path()
            .ok()
            .and_then(|path| fs::read(path).ok())
            .and_then(|contents| serde_json::from_slice(&contents).ok());

        saved.unwrap_or(Self::new(today)).on(today)
    }

    pub fn minutes(&self) -> u64 {
        self.online.as_secs() / 60
    }

    /// Adds the time since the last check, and saves whenever the total reaches another minute.
    pub fn add(&mut self, elapsed: Duration) -> Result<()> {
        let updated = self.on(ZonedDateTime::now().date()).plus(elapsed);
        let is_due = (updated.date, updated.minutes()) != (self.date, self.minutes());
        *self = updated;

        if is_due {
            self.save()?;
        }

        Ok(())
    }

    fn new(date: Date) -> Self {
        Self {
            date,
            online: Duration::ZERO,
        }
    }

    fn on(self, today: Date) -> Self {
        if self.date == today { self } else { Self::new(today) }
    }

    fn plus(self, elapsed: Duration) -> Self {
        let counted = if elapsed > LONGEST_GAP { Duration::ZERO } else { elapsed };

        Self {
            online: self.online + counted,
            ..self
        }
    }

    fn save(&self) -> Result<()> {
        let path = path()?;
        let draft = path.with_extension("tmp");

        config::write_private(&draft, &serde_json::to_vec(self)?)?;
        fs::rename(draft, path)?;

        Ok(())
    }
}

fn path() -> Result<PathBuf> {
    Ok(config::directory()?.join("online-today.json"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn a_new_day_starts_from_zero() {
        let monday = OnlineToday::new(date(2026, 12, 21)).plus(Duration::from_secs(30));

        assert_eq!(monday.on(date(2026, 12, 21)), monday);
        assert_eq!(monday.on(date(2026, 12, 22)), OnlineToday::new(date(2026, 12, 22)));
    }

    #[test]
    fn time_asleep_does_not_count() {
        let mut today = OnlineToday::new(date(2026, 12, 21));
        for _ in 0..40 {
            today = today.plus(Duration::from_secs(3));
        }

        assert_eq!(today.minutes(), 2);
        assert_eq!(today.plus(Duration::from_secs(3600)), today);
    }
}
