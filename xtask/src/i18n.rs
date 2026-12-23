//! i18n catalogue validation and Android resource generation.
//!
//! `i18n/en.json` and `i18n/bn.json` are the single source of truth for user-facing text.
//! Android string resources are generated from them at build time and are never committed.
//!
//! The catalogue is flat: one key per string, dot separated, for example
//! `"home.next_prayer.label": "Next prayer"`. See `i18n/README.md` for the naming rules.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

/// A supported locale and the Android resource directory it maps to.
#[derive(Clone, Copy)]
struct Locale {
    code: &'static str,
    android_dir: &'static str,
}

/// Locales are listed in order; the first one is the reference catalogue that defines keys
/// and placeholder numbering.
const LOCALES: &[Locale] = &[
    Locale {
        code: "en",
        android_dir: "values",
    },
    Locale {
        code: "bn",
        android_dir: "values-bn",
    },
];

/// A parsed catalogue for one locale.
struct Catalog {
    locale: Locale,
    entries: BTreeMap<String, String>,
}

/// One piece of a message: literal text or a `{placeholder}`.
#[derive(Debug, PartialEq, Eq)]
enum Token {
    Text(String),
    Placeholder(String),
}

pub fn check() -> Result<(), Vec<String>> {
    let catalogs = load_all()?;
    validate(&catalogs)
}

pub fn generate() -> Result<(), Vec<String>> {
    let catalogs = load_all()?;
    validate(&catalogs)?;

    let reference = &catalogs[0];
    let positions = placeholder_positions(reference);
    let res_dir = generated_res_dir();
    let mut generated = 0usize;

    for catalog in &catalogs {
        let xml = render_resources(catalog, &positions);
        let path = res_dir.join(catalog.locale.android_dir).join("strings.xml");
        if write_if_changed(&path, &xml)? {
            println!("wrote {}", display_path(&path));
            generated += 1;
        }
    }

    println!(
        "i18n: {} catalogue(s), {} resource file(s) updated",
        catalogs.len(),
        generated
    );
    Ok(())
}

fn load_all() -> Result<Vec<Catalog>, Vec<String>> {
    let mut catalogs = Vec::new();
    let mut problems = Vec::new();

    for locale in LOCALES {
        let path = i18n_dir().join(format!("{}.json", locale.code));
        match load_catalog(*locale, &path) {
            Ok(catalog) => catalogs.push(catalog),
            Err(mut errors) => problems.append(&mut errors),
        }
    }

    if problems.is_empty() {
        Ok(catalogs)
    } else {
        Err(problems)
    }
}

fn load_catalog(locale: Locale, path: &Path) -> Result<Catalog, Vec<String>> {
    let text = fs::read_to_string(path)
        .map_err(|error| vec![format!("{}: cannot read: {error}", display_path(path))])?;
    let value: serde_json::Value = serde_json::from_str(&text)
        .map_err(|error| vec![format!("{}: invalid JSON: {error}", display_path(path))])?;
    let object = value.as_object().ok_or_else(|| {
        vec![format!(
            "{}: the top level must be a JSON object of key to string",
            display_path(path)
        )]
    })?;

    let mut entries = BTreeMap::new();
    let mut problems = Vec::new();

    for (key, raw) in object {
        match raw.as_str() {
            Some(text) => {
                entries.insert(key.clone(), text.to_owned());
            }
            None => problems.push(format!(
                "{}: the value of {key:?} must be a string",
                display_path(path)
            )),
        }
    }

    if problems.is_empty() {
        Ok(Catalog { locale, entries })
    } else {
        Err(problems)
    }
}

fn validate(catalogs: &[Catalog]) -> Result<(), Vec<String>> {
    let mut problems = Vec::new();
    let reference = &catalogs[0];

    for catalog in catalogs {
        validate_entries(catalog, &mut problems);
    }

    for catalog in &catalogs[1..] {
        for key in reference.entries.keys() {
            if !catalog.entries.contains_key(key) {
                problems.push(format!(
                    "{}: {key:?} is missing (present in {})",
                    catalog.locale.code, reference.locale.code
                ));
            }
        }
        for key in catalog.entries.keys() {
            if !reference.entries.contains_key(key) {
                problems.push(format!(
                    "{}: {key:?} does not exist in {}",
                    catalog.locale.code, reference.locale.code
                ));
            }
        }

        for (key, value) in &catalog.entries {
            let Some(reference_value) = reference.entries.get(key) else {
                continue;
            };
            let (Ok(tokens), Ok(reference_tokens)) = (tokenize(value), tokenize(reference_value))
            else {
                continue;
            };
            let found = placeholder_names(&tokens);
            let expected = placeholder_names(&reference_tokens);
            if found != expected {
                problems.push(format!(
                    "{}: {key:?} uses placeholders {found:?} but {} uses {expected:?}",
                    catalog.locale.code, reference.locale.code
                ));
            }
        }
    }

    validate_resource_names(reference, &mut problems);

    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
}

fn validate_entries(catalog: &Catalog, problems: &mut Vec<String>) {
    for (key, value) in &catalog.entries {
        if let Err(reason) = validate_key(key) {
            problems.push(format!("{}: {key:?}: {reason}", catalog.locale.code));
        }
        if value.trim().is_empty() {
            problems.push(format!(
                "{}: {key:?}: value must not be empty",
                catalog.locale.code
            ));
        }
        if value.trim() != value {
            problems.push(format!(
                "{}: {key:?}: value must not start or end with whitespace",
                catalog.locale.code
            ));
        }
        if let Err(reason) = tokenize(value) {
            problems.push(format!("{}: {key:?}: {reason}", catalog.locale.code));
        }
    }
}

fn validate_key(key: &str) -> Result<(), String> {
    let Some((_, _)) = key.split_once('.') else {
        return Err(
            "key must be dot separated, at least two segments, e.g. \"home.next_prayer.label\""
                .to_owned(),
        );
    };

    for segment in key.split('.') {
        if segment.is_empty() {
            return Err("key must not contain an empty segment".to_owned());
        }
        if segment.contains("__") || segment.ends_with('_') {
            return Err(format!(
                "segment {segment:?} must not contain \"__\" or end with \"_\""
            ));
        }
        let mut characters = segment.chars();
        let starts_well = characters
            .next()
            .is_some_and(|character| character.is_ascii_lowercase());
        let rest_well = characters.all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
        });
        if !starts_well || !rest_well {
            return Err(format!(
                "segment {segment:?} must be lower_snake_case, starting with a letter"
            ));
        }
    }

    Ok(())
}

/// Two keys that differ only by dots versus underscores would produce the same Android
/// resource name, which silently merges two strings.
fn validate_resource_names(reference: &Catalog, problems: &mut Vec<String>) {
    let mut seen: BTreeMap<String, &str> = BTreeMap::new();
    for key in reference.entries.keys() {
        let name = android_resource_name(key);
        if let Some(other) = seen.insert(name.clone(), key) {
            problems.push(format!(
                "{}: keys {other:?} and {key:?} both generate the Android name {name:?}",
                reference.locale.code
            ));
        }
    }
}

fn placeholder_positions(reference: &Catalog) -> BTreeMap<String, BTreeMap<String, usize>> {
    let mut positions: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();

    for (key, value) in &reference.entries {
        let Ok(tokens) = tokenize(value) else {
            continue;
        };
        let mut for_key: BTreeMap<String, usize> = BTreeMap::new();
        for token in &tokens {
            if let Token::Placeholder(name) = token {
                let next = for_key.len() + 1;
                for_key.entry(name.clone()).or_insert(next);
            }
        }
        positions.insert(key.clone(), for_key);
    }

    positions
}

fn render_resources(
    catalog: &Catalog,
    positions: &BTreeMap<String, BTreeMap<String, usize>>,
) -> String {
    let mut out = String::new();
    out.push_str("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n");
    let _ = writeln!(
        out,
        "<!-- Generated from i18n/{}.json by `cargo xtask i18n generate`. Do not edit. -->",
        catalog.locale.code
    );

    if catalog.entries.is_empty() {
        out.push_str("<resources />\n");
        return out;
    }

    out.push_str("<resources>\n");

    for (key, value) in &catalog.entries {
        let name = android_resource_name(key);
        let tokens = tokenize(value).unwrap_or_else(|_| Vec::new());
        let has_arguments = tokens
            .iter()
            .any(|token| matches!(token, Token::Placeholder(_)));

        let mut body = String::new();
        for token in &tokens {
            match token {
                Token::Text(text) => body.push_str(&escape_android_text(text, has_arguments)),
                Token::Placeholder(name) => {
                    let position = positions
                        .get(key)
                        .and_then(|for_key| for_key.get(name))
                        .copied()
                        .unwrap_or(1);
                    let _ = write!(body, "%{position}$s");
                }
            }
        }

        let body = escape_xml(&body);
        // A literal percent is only a format risk when the resource is formatted.
        let formatted = if !has_arguments && body.contains('%') {
            " formatted=\"false\""
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "    <string name=\"{name}\"{formatted}>\"{body}\"</string>"
        );
    }

    out.push_str("</resources>\n");
    out
}

fn android_resource_name(key: &str) -> String {
    key.replace('.', "_")
}

fn tokenize(value: &str) -> Result<Vec<Token>, String> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut cursor = 0usize;
    let mut literal_start = 0usize;

    while cursor < value.len() {
        let byte = value.as_bytes()[cursor];
        match byte {
            b'{' => {
                let Some(offset) = value[cursor + 1..].find('}') else {
                    return Err(format!("unclosed placeholder in {value:?}"));
                };
                let close = cursor + 1 + offset;
                let name = &value[cursor + 1..close];
                if !is_placeholder_name(name) {
                    return Err(format!(
                        "placeholder {{{name}}} must be a letter followed by letters, digits or \"_\""
                    ));
                }
                if cursor > literal_start {
                    tokens.push(Token::Text(value[literal_start..cursor].to_owned()));
                }
                tokens.push(Token::Placeholder(name.to_owned()));
                cursor = close + 1;
                literal_start = cursor;
            }
            b'}' => return Err(format!("unmatched \"}}\" in {value:?}")),
            _ => cursor += 1,
        }
    }

    if literal_start < value.len() || tokens.is_empty() {
        tokens.push(Token::Text(value[literal_start..].to_owned()));
    }

    Ok(tokens)
}

fn is_placeholder_name(name: &str) -> bool {
    let mut characters = name.chars();
    let starts_well = characters
        .next()
        .is_some_and(|character| character.is_ascii_alphabetic());
    starts_well && characters.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

fn placeholder_names(tokens: &[Token]) -> BTreeSet<&str> {
    tokens
        .iter()
        .filter_map(|token| match token {
            Token::Placeholder(name) => Some(name.as_str()),
            Token::Text(_) => None,
        })
        .collect()
}

/// Android string escaping, applied to literal text only (placeholders become `%N$s`).
fn escape_android_text(text: &str, has_arguments: bool) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\'' => out.push_str("\\'"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '%' if has_arguments => out.push_str("%%"),
            other => out.push(other),
        }
    }
    out
}

fn escape_xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn write_if_changed(path: &Path, contents: &str) -> Result<bool, Vec<String>> {
    if let Ok(existing) = fs::read_to_string(path)
        && existing == contents
    {
        return Ok(false);
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| vec![format!("{}: cannot create: {error}", display_path(parent))])?;
    }
    fs::write(path, contents)
        .map_err(|error| vec![format!("{}: cannot write: {error}", display_path(path))])?;
    Ok(true)
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask must live in the repository root")
        .to_path_buf()
}

fn i18n_dir() -> PathBuf {
    repo_root().join("i18n")
}

fn generated_res_dir() -> PathBuf {
    repo_root().join("apps/android/app/build/generated/i18n/res")
}

fn display_path(path: &Path) -> String {
    path.strip_prefix(repo_root())
        .unwrap_or(path)
        .display()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog(code: &'static str, android_dir: &'static str, entries: &[(&str, &str)]) -> Catalog {
        Catalog {
            locale: Locale { code, android_dir },
            entries: entries
                .iter()
                .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
                .collect(),
        }
    }

    #[test]
    fn renders_an_empty_catalogue_without_a_resource_list() {
        let english = catalog("en", "values", &[]);
        let xml = render_resources(&english, &placeholder_positions(&english));
        assert!(xml.contains("<resources />"), "{xml}");
    }

    #[test]
    fn converts_placeholders_to_positional_arguments() {
        let english = catalog(
            "en",
            "values",
            &[("home.next_prayer.remaining", "{minutes} min at {time}")],
        );
        let xml = render_resources(&english, &placeholder_positions(&english));
        assert!(
            xml.contains(
                r#"<string name="home_next_prayer_remaining">"%1$s min at %2$s"</string>"#
            ),
            "{xml}"
        );
    }

    #[test]
    fn translated_keys_keep_the_reference_argument_positions() {
        let english = catalog(
            "en",
            "values",
            &[("home.countdown.label", "{prayer} in {time}")],
        );
        let bengali = catalog(
            "bn",
            "values-bn",
            &[("home.countdown.label", "{time} পরে {prayer}")],
        );
        let xml = render_resources(&bengali, &placeholder_positions(&english));
        assert!(
            xml.contains(r#"<string name="home_countdown_label">"%2$s পরে %1$s"</string>"#),
            "{xml}"
        );
    }

    #[test]
    fn escapes_android_quoting_and_xml_entities() {
        let english = catalog(
            "en",
            "values",
            &[("common.label_note", "A & B <ok> \"it's\" 50%")],
        );
        let xml = render_resources(&english, &placeholder_positions(&english));
        assert!(xml.contains(r#"formatted="false""#), "{xml}");
        assert!(
            xml.contains("A &amp; B &lt;ok&gt; \\\"it\\'s\\\" 50%"),
            "{xml}"
        );
    }

    #[test]
    fn doubles_literal_percent_when_the_string_is_formatted() {
        let english = catalog(
            "en",
            "values",
            &[("home.progress.label", "{done}% of {total}%")],
        );
        let xml = render_resources(&english, &placeholder_positions(&english));
        assert!(xml.contains(r#"">"%1$s%% of %2$s%%""#), "{xml}");
    }

    #[test]
    fn tokenize_mixed_text_and_placeholders() {
        let tokens = tokenize("Next prayer in {minutes} at {time}").expect("valid");
        assert_eq!(
            tokens,
            vec![
                Token::Text("Next prayer in ".to_owned()),
                Token::Placeholder("minutes".to_owned()),
                Token::Text(" at ".to_owned()),
                Token::Placeholder("time".to_owned()),
            ]
        );
    }

    #[test]
    fn tokenize_rejects_unclosed_placeholder() {
        assert!(tokenize("hello {name").is_err());
    }

    #[test]
    fn tokenize_rejects_stray_closing_brace() {
        assert!(tokenize("hello name}").is_err());
    }

    #[test]
    fn tokenize_rejects_empty_placeholder() {
        assert!(tokenize("hello {}").is_err());
    }

    #[test]
    fn key_validation_accepts_structured_keys() {
        assert!(validate_key("home.next_prayer.label").is_ok());
        assert!(validate_key("common.action_cancel").is_ok());
    }

    #[test]
    fn key_validation_rejects_flat_or_malformed_keys() {
        assert!(validate_key("Homepage").is_err());
        assert!(validate_key("home..label").is_err());
        assert!(validate_key("home.NextPrayer").is_err());
        assert!(validate_key("home.next__prayer").is_err());
        assert!(validate_key("home.1prayer").is_err());
    }

    #[test]
    fn android_names_join_segments_with_underscores() {
        assert_eq!(
            android_resource_name("home.next_prayer.label"),
            "home_next_prayer_label"
        );
    }

    #[test]
    fn android_text_escapes_literals_and_percent() {
        assert_eq!(
            escape_android_text("50% of \"it's\"\n", true),
            "50%% of \\\"it\\'s\\\"\\n"
        );
        assert_eq!(escape_android_text("50%", false), "50%");
    }
}
