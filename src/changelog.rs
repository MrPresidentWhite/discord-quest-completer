//! The changelog embedded from `CHANGELOG.md` ("Keep a Changelog" layout:
//! one `## [version] - date` section per release, newest first).

const CHANGELOG: &str = include_str!("../CHANGELOG.md");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub version: String,
    pub date: Option<String>,
    /// The section's Markdown without its heading.
    pub notes: String,
}

/// All releases, newest first.
pub fn entries() -> Vec<Entry> {
    parse(CHANGELOG)
}

fn parse(text: &str) -> Vec<Entry> {
    let mut entries: Vec<Entry> = Vec::new();
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            let (version, date) = match heading.split_once(" - ") {
                Some((v, d)) => (v, Some(d.trim().to_string())),
                None => (heading, None),
            };
            let version = version.trim().trim_start_matches('[').trim_end_matches(']');
            entries.push(Entry {
                version: version.to_string(),
                date,
                notes: String::new(),
            });
        } else if let Some(entry) = entries.last_mut() {
            entry.notes.push_str(line);
            entry.notes.push('\n');
        }
    }
    for entry in &mut entries {
        entry.notes = entry.notes.trim().to_string();
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sections_newest_first() {
        let entries = parse(
            "# Changelog\n\nIntro.\n\n## [1.1.0] - 2027-01-02\n### Added\n- B\n\n## [1.0.0]\n- A\n",
        );
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].version, "1.1.0");
        assert_eq!(entries[0].date.as_deref(), Some("2027-01-02"));
        assert_eq!(entries[0].notes, "### Added\n- B");
        assert_eq!(entries[1].version, "1.0.0");
        assert_eq!(entries[1].date, None);
        assert_eq!(entries[1].notes, "- A");
    }

    #[test]
    fn the_current_version_has_an_entry() {
        assert!(
            entries()
                .iter()
                .any(|e| e.version == env!("CARGO_PKG_VERSION")),
            "add a section for {} to CHANGELOG.md",
            env!("CARGO_PKG_VERSION")
        );
    }
}
