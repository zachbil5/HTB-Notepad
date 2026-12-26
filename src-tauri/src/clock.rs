//! Local time in the formats the vault uses, and durations between the
//! timestamps stored in frontmatter.

use jiff::{Timestamp, ZonedDateTime};

/// One instant, formatted several ways (so a note's title and file name agree).
pub struct Moment(ZonedDateTime);

impl Moment {
    pub fn now() -> Self {
        Self(ZonedDateTime::now())
    }
    /// `2026-11-08T19:23:39-05:00`: frontmatter timestamps (created, owned).
    pub fn iso(&self) -> String {
        self.0.strftime("%Y-%m-%dT%H:%M:%S%:z").to_string()
    }
    /// `2026-11-08`: dates shown in notes.
    pub fn date(&self) -> String {
        self.0.strftime("%Y-%m-%d").to_string()
    }
    /// `2026-11-08 19:23`: timeline entries and scan notes.
    pub fn minute(&self) -> String {
        self.0.strftime("%Y-%m-%d %H:%M").to_string()
    }
    /// `20261108-192339`: sortable file names.
    pub fn file_stamp(&self) -> String {
        self.0.strftime("%Y%m%d-%H%M%S").to_string()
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
    let a: Timestamp = from.parse().ok()?;
    let b: Timestamp = to.parse().ok()?;
    let mins = b.duration_since(a).as_secs() / 60;
    (mins >= 0).then_some(mins)
}

/// A stored timestamp as seconds since 1970, for ordering moments that
/// may carry different offsets; None if it can't be read.
pub fn epoch_seconds(stamp: &str) -> Option<i64> {
    stamp.parse::<Timestamp>().ok().map(|t| t.as_second())
}

/// A `YYYY-MM-DD` date moved by `days`; None if it isn't a real date.
pub fn add_days(date: &str, days: i64) -> Option<String> {
    let d: jiff::civil::Date = date.trim().parse().ok()?;
    d.checked_add(jiff::Span::new().days(days)).ok().map(|d| d.to_string())
}

/// Minutes as "3h 25m", or "2d 4h" from a day up.
pub fn format_minutes(mins: i64) -> String {
    if mins >= 1440 {
        format!("{}d {}h", mins / 1440, mins % 1440 / 60)
    } else {
        format!("{}h {}m", mins / 60, mins % 60)
    }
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

    #[test]
    fn formats_match_what_vaults_already_hold() {
        // Pinned instant, so the shapes are checked exactly, offset included.
        let z: ZonedDateTime = "2026-11-08T19:23:39-05:00[-05:00]".parse().unwrap();
        let m = Moment(z);
        assert_eq!(m.iso(), "2026-11-08T19:23:39-05:00");
        assert_eq!(m.date(), "2026-11-08");
        assert_eq!(m.minute(), "2026-11-08 19:23");
        assert_eq!(m.file_stamp(), "20261108-192339");
        // Timestamps written by the old chrono code still parse, with or
        // without seconds' fractions, and across offsets.
        assert_eq!(minutes_between("2026-11-08T19:23:39-05:00", "2026-11-09T00:30:00+00:00"), Some(6));
        assert_eq!(minutes_between("2026-11-08T10:00:00.5+00:00", "2026-11-08T10:59:59+00:00"), Some(59));
        assert_eq!(minutes_between("2026-11-08T10:00:00", "2026-11-08T11:00:00+00:00"), None, "no offset: not ours");
        // Ordering goes by the instant, not the text: 19:23 at -05:00 is after 00:00 UTC.
        assert!(epoch_seconds("2026-11-08T19:23:39-05:00") > epoch_seconds("2026-11-09T00:00:00+00:00"));
        assert_eq!(epoch_seconds("soon"), None);
    }
}
