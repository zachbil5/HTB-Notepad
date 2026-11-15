//! Local time in the formats the vault uses, and durations between the
//! timestamps stored in frontmatter.

use chrono::{DateTime, Local};

/// One instant, formatted several ways (so a note's title and file name agree).
pub struct Moment(DateTime<Local>);

impl Moment {
    pub fn now() -> Self {
        Self(Local::now())
    }
    /// `2026-11-08T19:23:39-05:00`: frontmatter timestamps (created, owned).
    pub fn iso(&self) -> String {
        self.0.format("%Y-%m-%dT%H:%M:%S%:z").to_string()
    }
    /// `2026-11-08`: dates shown in notes.
    pub fn date(&self) -> String {
        self.0.format("%Y-%m-%d").to_string()
    }
    /// `2026-11-08 19:23`: timeline entries and scan notes.
    pub fn minute(&self) -> String {
        self.0.format("%Y-%m-%d %H:%M").to_string()
    }
    /// `20261108-192339`: sortable file names.
    pub fn file_stamp(&self) -> String {
        self.0.format("%Y%m%d-%H%M%S").to_string()
    }
}

pub fn now_iso() -> String {
    Moment::now().iso()
}

pub fn today() -> String {
    Moment::now().date()
}

/// Whole minutes between two stored timestamps; None if either can't be
/// read or the end is before the start.
pub fn minutes_between(from: &str, to: &str) -> Option<i64> {
    let a = DateTime::parse_from_rfc3339(from).ok()?;
    let b = DateTime::parse_from_rfc3339(to).ok()?;
    let mins = (b - a).num_minutes();
    (mins >= 0).then_some(mins)
}

/// Minutes as "3h 25m", or "2d 4h" from a day up.
pub fn format_minutes(mins: i64) -> String {
    if mins >= 1440 { format!("{}d {}h", mins / 1440, mins % 1440 / 60) } else { format!("{}h {}m", mins / 60, mins % 60) }
}

/// Time between two stored timestamps, as "3h 25m" or "2d 4h"; None if
/// either can't be read or the end is before the start.
pub fn elapsed(from: &str, to: &str) -> Option<String> {
    minutes_between(from, to).map(format_minutes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elapsed_formats() {
        assert_eq!(elapsed("2026-11-08T10:00:00+00:00", "2026-11-08T13:25:00+00:00").as_deref(), Some("3h 25m"));
        assert_eq!(elapsed("2026-11-08T10:00:00+00:00", "2026-11-10T14:00:00+00:00").as_deref(), Some("2d 4h"));
        assert_eq!(elapsed("2026-11-08T10:00:00+00:00", "2026-11-07T10:00:00+00:00"), None);
        assert_eq!(elapsed("yesterday", "2026-11-07T10:00:00+00:00"), None);
    }

    #[test]
    fn iso_round_trips() {
        let m = Moment::now();
        assert_eq!(elapsed(&m.iso(), &m.iso()).as_deref(), Some("0h 0m"));
        assert_eq!(m.date().len(), 10);
        assert_eq!(m.file_stamp().len(), 15);
    }
}
