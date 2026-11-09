//! Strict YAML-subset frontmatter, enough for Obsidian-style properties:
//!
//! ```yaml
//! key: value            # plain or "double" / 'single' quoted scalar
//! list: [a, "b c"]      # inline list
//! map:                  # one-level block map
//!   KEY: value
//! items:                # one-level block list
//!   - a
//! ```
//!
//! There are no anchors, aliases, tags, multi-line strings or deeper nesting,
//! so there's nothing for a YAML bomb to abuse and the output stays stable.
//! Anything outside the subset is a clear error, never silently misread.

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Scalar(String),
    List(Vec<String>),
    Map(Vec<(String, String)>),
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Frontmatter {
    pub entries: Vec<(String, Value)>,
}

impl Frontmatter {
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    /// A single value; None when missing or empty. A list or map is an error
    /// (for strictly checked notes such as box.md).
    pub fn scalar(&self, key: &str) -> Result<Option<&str>, String> {
        match self.get(key) {
            None => Ok(None),
            Some(Value::Scalar(s)) if s.is_empty() => Ok(None),
            Some(Value::Scalar(s)) => Ok(Some(s)),
            Some(_) => Err(format!("`{key}` must be a single value")),
        }
    }

    /// A single value as text; "" when missing or not a single value (for
    /// lenient reads, where a bad field just means "not set").
    pub fn text(&self, key: &str) -> &str {
        match self.get(key) {
            Some(Value::Scalar(s)) => s,
            _ => "",
        }
    }

    /// A list, or a single value as a one-item list; empty items dropped.
    pub fn list(&self, key: &str) -> Vec<&str> {
        match self.get(key) {
            Some(Value::List(l)) => l.iter().map(String::as_str).filter(|s| !s.trim().is_empty()).collect(),
            Some(Value::Scalar(s)) if !s.trim().is_empty() => vec![s.as_str()],
            _ => Vec::new(),
        }
    }

    /// Replace in place (keeping the key's position) or append.
    pub fn set(&mut self, key: &str, value: Value) {
        match self.entries.iter_mut().find(|(k, _)| k == key) {
            Some(slot) => slot.1 = value,
            None => self.entries.push((key.to_string(), value)),
        }
    }
}

const MAX_LINES: usize = 500;

/// Split a document into its frontmatter block and body.
/// Returns `(None, doc)` when the document doesn't start with `---`.
pub fn split(doc: &str) -> Result<(Option<Frontmatter>, &str), String> {
    let Some(rest) = doc.strip_prefix("---\n").or_else(|| doc.strip_prefix("---\r\n")) else {
        return Ok((None, doc));
    };
    let mut offset = 0;
    for (n, line) in rest.split_inclusive('\n').enumerate() {
        if n > MAX_LINES {
            break;
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed == "---" || trimmed == "..." {
            let fm = parse(&rest[..offset])?;
            return Ok((Some(fm), &rest[offset + line.len()..]));
        }
        offset += line.len();
    }
    Err("frontmatter is missing its closing '---' line".into())
}

fn valid_key(k: &str) -> bool {
    !k.is_empty() && k.len() <= 64 && k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn is_indented(line: &str) -> bool {
    line.starts_with(' ') || line.starts_with('\t')
}

pub fn parse(src: &str) -> Result<Frontmatter, String> {
    let lines: Vec<&str> = src.lines().collect();
    let mut fm = Frontmatter::default();
    let mut i = 0;
    while i < lines.len() {
        let raw = lines[i];
        let lno = i + 1;
        i += 1;
        let line = raw.trim_end();
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        if is_indented(raw) {
            return Err(format!("line {lno}: unexpected indentation"));
        }
        let (key, rest) = line.split_once(':').ok_or_else(|| format!("line {lno}: expected `key: value`"))?;
        let key = key.trim();
        if !valid_key(key) {
            return Err(format!("line {lno}: invalid key {key:?}"));
        }
        if fm.get(key).is_some() {
            return Err(format!("line {lno}: duplicate key {key:?}"));
        }
        let rest = rest.trim();
        let value = if rest.is_empty() || rest.starts_with('#') {
            // Block list or map on the following indented lines.
            let mut list = Vec::new();
            let mut map = Vec::new();
            while i < lines.len() && (is_indented(lines[i]) || lines[i].trim().is_empty()) {
                let t = lines[i].trim();
                let n = i + 1;
                i += 1;
                if t.is_empty() || t.starts_with('#') {
                    continue;
                }
                if t == "-" {
                    list.push(String::new());
                } else if let Some(item) = t.strip_prefix("- ") {
                    list.push(parse_scalar(item.trim(), n)?);
                } else {
                    let (k, v) = t.split_once(':').ok_or_else(|| format!("line {n}: expected `- item` or `key: value`"))?;
                    let k = k.trim();
                    if !valid_key(k) {
                        return Err(format!("line {n}: invalid key {k:?}"));
                    }
                    map.push((k.to_string(), parse_scalar(v.trim(), n)?));
                }
            }
            match (list.is_empty(), map.is_empty()) {
                (true, true) => Value::Scalar(String::new()),
                (false, true) => Value::List(list),
                (true, false) => Value::Map(map),
                (false, false) => return Err(format!("line {lno}: {key:?} mixes list items and keys")),
            }
        } else if rest.starts_with('[') {
            Value::List(inline_list(rest, lno)?)
        } else {
            Value::Scalar(parse_scalar(rest, lno)?)
        };
        fm.entries.push((key.to_string(), value));
    }
    Ok(fm)
}

/// Parse a scalar: "double" (with \" \\ \n \t escapes), 'single' ('' escape) or plain.
fn parse_scalar(s: &str, lno: usize) -> Result<String, String> {
    let after_quote = |rest: &str| {
        let rest = rest.trim();
        if rest.is_empty() || rest.starts_with('#') {
            Ok(())
        } else {
            Err(format!("line {lno}: unexpected text after quoted value"))
        }
    };
    if let Some(body) = s.strip_prefix('"') {
        let mut out = String::new();
        let mut chars = body.char_indices();
        while let Some((idx, c)) = chars.next() {
            match c {
                '"' => {
                    after_quote(&body[idx + 1..])?;
                    return Ok(out);
                }
                '\\' => match chars.next().map(|(_, e)| e) {
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    other => return Err(format!("line {lno}: unsupported escape \\{}", other.unwrap_or(' '))),
                },
                c => out.push(c),
            }
        }
        return Err(format!("line {lno}: unterminated \"string\""));
    }
    if let Some(body) = s.strip_prefix('\'') {
        let mut out = String::new();
        let mut chars = body.char_indices().peekable();
        while let Some((idx, c)) = chars.next() {
            if c == '\'' {
                if matches!(chars.peek(), Some((_, '\''))) {
                    chars.next();
                    out.push('\'');
                    continue;
                }
                after_quote(&body[idx + 1..])?;
                return Ok(out);
            }
            out.push(c);
        }
        return Err(format!("line {lno}: unterminated 'string'"));
    }
    let plain = match s.find(" #") {
        Some(i) => s[..i].trim_end(),
        None => s,
    };
    if plain.starts_with(['&', '*', '!', '|', '>', '{', '[', '%', '@', '`']) {
        return Err(format!("line {lno}: quote values starting with {:?}", &plain[..1]));
    }
    Ok(match plain {
        "~" | "null" => String::new(),
        p => p.to_string(),
    })
}

fn inline_list(s: &str, lno: usize) -> Result<Vec<String>, String> {
    let inner = s
        .strip_prefix('[')
        .and_then(|r| r.trim_end().strip_suffix(']'))
        .ok_or_else(|| format!("line {lno}: unterminated [list]"))?;
    let mut items = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    // Inside "double quotes", \x is an escape: an escaped quote doesn't end
    // the item (serialize writes `"a\"b"` for an item containing a quote).
    let mut escaped = false;
    for c in inner.chars() {
        if escaped {
            escaped = false;
            cur.push(c);
            continue;
        }
        match (quote, c) {
            (Some('"'), '\\') => {
                escaped = true;
                cur.push(c);
            }
            (None, '"' | '\'') => {
                quote = Some(c);
                cur.push(c);
            }
            (Some(q), c) if c == q => {
                quote = None;
                cur.push(c);
            }
            (None, ',') => {
                items.push(parse_scalar(cur.trim(), lno)?);
                cur.clear();
            }
            (_, c) => cur.push(c),
        }
    }
    if quote.is_some() {
        return Err(format!("line {lno}: unterminated quote in list"));
    }
    if !cur.trim().is_empty() || !items.is_empty() {
        items.push(parse_scalar(cur.trim(), lno)?);
    }
    Ok(items)
}

fn quote(s: &str) -> String {
    let plain = !s.is_empty()
        && s.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && s.chars().all(|c| c.is_ascii_alphanumeric() || "._/@+-:".contains(c))
        && !s.contains("://")
        // A plain `null` reads back as empty (parse_scalar), so the text "null" is quoted.
        && s != "null";
    if plain {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn serialize(fm: &Frontmatter) -> String {
    let mut out = String::from("---\n");
    for (k, v) in &fm.entries {
        match v {
            Value::Scalar(s) if s.is_empty() => out.push_str(&format!("{k}:\n")),
            Value::Scalar(s) => out.push_str(&format!("{k}: {}\n", quote(s))),
            Value::List(items) => {
                let items: Vec<String> = items.iter().map(|s| quote(s)).collect();
                out.push_str(&format!("{k}: [{}]\n", items.join(", ")));
            }
            Value::Map(m) if m.is_empty() => out.push_str(&format!("{k}:\n")),
            Value::Map(m) => {
                out.push_str(&format!("{k}:\n"));
                for (mk, mv) in m {
                    out.push_str(&format!("  {mk}: {}\n", quote(mv)));
                }
            }
        }
    }
    out.push_str("---\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_supported_subset() {
        let doc = "---\ntype: box\nname: \"Lame Box\"\nip: 10.10.10.3 # comment\nquote: 'it''s'\nhosts: [lame.htb, \"dev.lame.htb\"]\nempty: []\nvars:\n  LPORT: \"4444\"\n  USER: admin\nitems:\n  - a\n  - \"b c\"\nnothing:\n---\n# Body\n";
        let (fm, body) = split(doc).unwrap();
        let fm = fm.unwrap();
        assert_eq!(body, "# Body\n");
        assert_eq!(fm.get("name"), Some(&Value::Scalar("Lame Box".into())));
        assert_eq!(fm.get("ip"), Some(&Value::Scalar("10.10.10.3".into())));
        assert_eq!(fm.get("quote"), Some(&Value::Scalar("it's".into())));
        assert_eq!(fm.get("hosts"), Some(&Value::List(vec!["lame.htb".into(), "dev.lame.htb".into()])));
        assert_eq!(fm.get("empty"), Some(&Value::List(vec![])));
        assert_eq!(
            fm.get("vars"),
            Some(&Value::Map(vec![("LPORT".into(), "4444".into()), ("USER".into(), "admin".into())]))
        );
        assert_eq!(fm.get("items"), Some(&Value::List(vec!["a".into(), "b c".into()])));
        assert_eq!(fm.get("nothing"), Some(&Value::Scalar(String::new())));
    }

    #[test]
    fn roundtrips() {
        let mut fm = Frontmatter::default();
        fm.set("name", Value::Scalar("Lame".into()));
        fm.set("tricky", Value::Scalar("a \"b\" \\ c # d: e".into()));
        fm.set("blank", Value::Scalar(String::new()));
        fm.set("url", Value::Scalar("http://x.htb/a".into()));
        fm.set("hosts", Value::List(vec!["a.htb".into(), "with space".into()]));
        fm.set("vars", Value::Map(vec![("K".into(), "v'1".into())]));
        let text = serialize(&fm);
        let (parsed, body) = split(&text).unwrap();
        assert_eq!(parsed.unwrap(), fm);
        assert_eq!(body, "");
    }

    #[test]
    fn no_frontmatter() {
        assert_eq!(split("# Title\n---\n").unwrap(), (None, "# Title\n---\n"));
    }

    #[test]
    fn rejects_outside_subset() {
        for bad in [
            "---\nkey: value\n",              // unterminated block
            "---\n  indented: x\n---\n",      // stray indentation
            "---\na: &anchor x\n---\n",       // anchors
            "---\na: *alias\n---\n",          // aliases
            "---\na: \"open\n---\n",          // unterminated string
            "---\na: 1\na: 2\n---\n",         // duplicates
            "---\nm:\n  - x\n  k: v\n---\n",  // mixed block
            "---\nno colon here\n---\n",
        ] {
            assert!(split(bad).is_err(), "{bad:?} should be rejected");
        }
    }

    /// Found by fuzzing: a list item containing `"` was written as `"a\"b"`
    /// but the list reader ended the item at the escaped quote.
    #[test]
    fn list_items_with_quotes_and_backslashes_roundtrip() {
        let mut fm = Frontmatter::default();
        let items = ["say \"hi\"", "back\\slash", "it's", "a, b", "\\\"", "plain"];
        fm.set("items", Value::List(items.iter().map(|s| s.to_string()).collect()));
        let doc = format!("{}body\n", serialize(&fm));
        let (back, _) = split(&doc).unwrap_or_else(|e| panic!("{e}: {doc}"));
        assert_eq!(back, Some(fm));
    }

    /// Found by fuzzing: `'null'` (the text) was written back as a plain
    /// `null`, which reads as an empty value.
    #[test]
    fn null_text_roundtrips() {
        let doc = "---\nk: 'null'\nl: ['null', null]\nm:\n  x: \"null\"\n---\nbody\n";
        let (fm, _) = split(doc).unwrap();
        let fm = fm.unwrap();
        assert_eq!(fm.get("k"), Some(&Value::Scalar("null".into())));
        let again = format!("{}body\n", serialize(&fm));
        assert_eq!(split(&again).unwrap().0, Some(fm), "{again}");
    }

    proptest::proptest! {
        /// Whatever values the app stores (scalars, lists, maps), `serialize`
        /// writes something `split` reads back unchanged.
        #[test]
        fn serialize_roundtrips_any_values(
            scalar in "[a-z \"'\\\\,#:\\[\\]{}&*|>~-]{0,12}",
            list in proptest::collection::vec("[a-z \"'\\\\,#:\\[\\]{}&*-]{0,12}", 0..5),
            map in proptest::collection::vec(("[a-z_]{1,8}", "[a-z \"'\\\\,#:\\[\\]{}&*-]{0,12}"), 0..4),
        ) {
            let mut fm = Frontmatter::default();
            fm.set("scalar", Value::Scalar(scalar));
            fm.set("list", Value::List(list));
            let mut seen = std::collections::BTreeSet::new();
            let map: Vec<(String, String)> = map.into_iter().filter(|(k, _)| seen.insert(k.clone())).collect();
            fm.set("map", Value::Map(map));
            let doc = format!("{}body\n", serialize(&fm));
            let (back, _) = split(&doc).map_err(|e| proptest::test_runner::TestCaseError::fail(format!("{e}: {doc}")))?;
            let back = back.expect("frontmatter present");
            // Empty values are stored as `key:` and read back as empty.
            for (key, value) in &fm.entries {
                let expected = match value {
                    Value::List(l) if l.is_empty() => Value::List(Vec::new()),
                    Value::Map(m) if m.is_empty() => Value::Scalar(String::new()),
                    v => v.clone(),
                };
                proptest::prop_assert_eq!(back.get(key), Some(&expected), "{}", doc);
            }
        }

        /// Hand-edited frontmatter is an error at worst, never a crash, and
        /// whatever parses survives a write and re-read.
        #[test]
        fn split_never_panics_and_roundtrips(body in "(([a-z_]{1,8}: ?[^\n]{0,20}|[a-z]{1,6}: \\[[\"'\\\\a-z, ]{0,16}\\]|  - [^\n]{0,10}|  [a-z]{1,6}: [^\n]{0,10}|[^\n]{0,20})\n){0,10}") {
            let doc = format!("---\n{body}---\nbody\n");
            if let Ok((Some(fm), _)) = split(&doc) {
                let again = serialize(&fm);
                let (back, _) = split(&format!("{again}body\n")).expect("serialized frontmatter parses");
                proptest::prop_assert_eq!(back, Some(fm));
            }
        }
    }
}
