//! The game's name as the pre-boot shows it (M11a, 28 Dec 2026). Before M11a the title line showed whatever name the
//! build carried, which could be a raw archive name ("...CLEAR WARFARE (1994)(SCORPIUS SOFTWARE) (CLEAN-...", run off
//! both edges) or an internal build name ("E-Motion (clean-sheet v0 snapshot)"). Now the pack's optional
//! `display_title` wins; otherwise the name is cleaned: TOSEC-style bracket and parenthesis tags and internal build
//! tags are stripped, and the year and publisher, when the tags give them, move to a smaller subtitle line.

/// A clean name and the optional "Publisher (year)" line under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayTitle {
    pub name: String,
    pub subtitle: Option<String>,
}

/// Words that mark an internal build, never part of a game's name.
const INTERNAL: [&str; 6] = [
    "clean-sheet",
    "clean sheet",
    "cleansheet",
    "snapshot",
    "translated",
    "work in progress",
];

fn internal(s: &str) -> bool {
    let l = s.to_ascii_lowercase();
    INTERNAL.iter().any(|t| l.contains(t))
}

/// A TOSEC date tag: "1994", "199x", "1994-05" or "1994-05-01"; the year it gives.
fn year_of(tag: &str) -> Option<String> {
    let y: String = tag.chars().take(4).collect();
    let ok = y.len() == 4
        && (y.starts_with("19") || y.starts_with("20"))
        && y[2..3].chars().all(|c| c.is_ascii_digit())
        && y[3..]
            .chars()
            .all(|c| c.is_ascii_digit() || c == 'x' || c == 'X')
        && tag[4..].chars().all(|c| c.is_ascii_digit() || c == '-');
    ok.then_some(y)
}

/// "GLOBAL THERMONUCLEAR WARFARE" to "Global Thermonuclear Warfare"; roman numerals stay upper case.
fn title_case(s: &str) -> String {
    let word = |w: &str| {
        if w.len() > 1 && w.chars().all(|c| "IVX".contains(c)) {
            return w.to_string();
        }
        let mut out = String::new();
        let mut start = true;
        for c in w.chars() {
            if start {
                out.extend(c.to_uppercase());
            } else {
                out.extend(c.to_lowercase());
            }
            start = !c.is_alphanumeric() && c != '\'';
        }
        out
    };
    s.split(' ').map(word).collect::<Vec<_>>().join(" ")
}

fn shouting(s: &str) -> bool {
    s.chars().any(|c| c.is_alphabetic()) && !s.chars().any(|c| c.is_lowercase())
}

/// The clean display name and subtitle of a raw pack or archive name.
pub fn clean(raw: &str) -> DisplayTitle {
    let mut s = raw.trim().to_string();
    for ext in [".adf", ".ipf", ".dms", ".hdf", ".lha", ".zip", ".nap"] {
        if s.to_ascii_lowercase().ends_with(ext) {
            s.truncate(s.len() - ext.len());
        }
    }
    let s = s.replace('_', " ");
    // the text outside brackets, and the parenthesis groups in order (a group left open runs to the end)
    let mut outside = String::new();
    let mut groups: Vec<String> = Vec::new();
    let mut depth = 0usize;
    let mut cur = String::new();
    let mut paren = false;
    for c in s.chars() {
        match c {
            '(' | '[' if depth == 0 => {
                depth = 1;
                paren = c == '(';
                cur.clear();
                outside.push(' ');
            }
            '(' | '[' => depth += 1,
            ')' | ']' if depth == 1 => {
                depth = 0;
                if paren {
                    groups.push(cur.trim().to_string());
                }
            }
            ')' | ']' if depth > 1 => depth -= 1,
            _ if depth > 0 => cur.push(c),
            _ => outside.push(c),
        }
    }
    // internal build tags outside brackets: "Name - clean-sheet v0 snapshot"
    let mut name: String = outside
        .split(" - ")
        .filter(|seg| !internal(seg))
        .collect::<Vec<_>>()
        .join(" - ");
    name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    name = name
        .trim_end_matches(|c: char| c == '-' || c == ',' || c.is_whitespace())
        .to_string();
    // TOSEC puts a leading article at the end: "Great Giana Sisters, The"
    for art in ["The", "A", "An", "THE", "AN"] {
        if let Some(head) = name.strip_suffix(&format!(", {art}")) {
            name = format!("{art} {head}");
            break;
        }
    }
    if shouting(&name) {
        name = title_case(&name);
    }
    if name.is_empty() {
        name = raw.trim().to_string();
    }
    let at = groups.iter().position(|g| year_of(g).is_some());
    let year = at.and_then(|i| year_of(&groups[i]));
    let publisher = at
        .and_then(|i| groups.get(i + 1))
        .filter(|p| !p.is_empty() && p.as_str() != "-" && !internal(p))
        .map(|p| {
            if shouting(p) {
                title_case(p)
            } else {
                p.clone()
            }
        });
    DisplayTitle {
        name,
        subtitle: subtitle(year.as_deref(), publisher.as_deref()),
    }
}

fn subtitle(year: Option<&str>, publisher: Option<&str>) -> Option<String> {
    match (publisher, year) {
        (Some(p), Some(y)) => Some(format!("{p} ({y})")),
        (Some(p), None) => Some(p.to_string()),
        (None, Some(y)) => Some(y.to_string()),
        (None, None) => None,
    }
}

/// The title the pre-boot shows: the pack's `display_title`, `year` and `publisher` when it has them (all optional
/// manifest fields, M11a), otherwise what `clean` makes of the game's own name.
pub fn display(
    raw: &str,
    display_title: Option<&str>,
    year: Option<&str>,
    publisher: Option<&str>,
) -> DisplayTitle {
    let derived = clean(raw);
    fn given(v: Option<&str>) -> Option<&str> {
        v.map(str::trim).filter(|v| !v.is_empty())
    }
    DisplayTitle {
        name: given(display_title)
            .map(String::from)
            .unwrap_or(derived.name),
        subtitle: if given(year).is_some() || given(publisher).is_some() {
            subtitle(given(year), given(publisher))
        } else {
            derived.subtitle
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(name: &str, sub: Option<&str>) -> DisplayTitle {
        DisplayTitle {
            name: name.into(),
            subtitle: sub.map(String::from),
        }
    }

    #[test]
    fn long_tosec_name_loses_its_tags_and_keeps_year_and_publisher() {
        assert_eq!(
            clean("GLOBAL THERMONUCLEAR WARFARE (1994)(SCORPIUS SOFTWARE)(Disk 1 of 2)(en)[cr XYZ][a2]"),
            t("Global Thermonuclear Warfare", Some("Scorpius Software (1994)"))
        );
        assert_eq!(
            clean("Great Giana Sisters, The (1987-11)(Rainbow Arts)[!].adf"),
            t("The Great Giana Sisters", Some("Rainbow Arts (1987)"))
        );
        // cut off mid-tag, as the old title line was
        assert_eq!(
            clean("Synthetic Warfare (199x)(-) (CLEAN-"),
            t("Synthetic Warfare", Some("199x"))
        );
    }

    #[test]
    fn internal_build_tags_are_stripped() {
        assert_eq!(
            clean("E-Motion (clean-sheet v0 snapshot)"),
            t("E-Motion", None)
        );
        assert_eq!(
            clean("Synthetic Game - clean-sheet v3 snapshot"),
            t("Synthetic Game", None)
        );
        assert_eq!(
            clean("SYNTHETIC II_(1990)(Test House)"),
            t("Synthetic II", Some("Test House (1990)"))
        );
    }

    #[test]
    fn short_and_single_word_names_are_unchanged() {
        assert_eq!(clean("Volfied"), t("Volfied", None));
        assert_eq!(
            clean("Speedball 2 - Brutal Deluxe"),
            t("Speedball 2 - Brutal Deluxe", None)
        );
        let word = "Supercalifragilisticexpialidociousandthensomemoreletters";
        assert_eq!(clean(word), t(word, None));
    }

    #[test]
    fn the_packs_fields_win() {
        assert_eq!(
            display(
                "GTW (1994)(Synthetic Soft)",
                Some("Global Thermonuclear Warfare"),
                None,
                None
            ),
            t(
                "Global Thermonuclear Warfare",
                Some("Synthetic Soft (1994)")
            )
        );
        assert_eq!(
            display("X (1994)(A)", None, Some("1995"), Some("B")),
            t("X", Some("B (1995)"))
        );
        assert_eq!(display("Plain", Some("  "), None, None), t("Plain", None));
    }
}
