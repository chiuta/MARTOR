//! `check-update`: asks GitHub whether a newer version of this program exists.
//!
//! It runs only when the user types the command. It reads the public list of releases (or of
//! tags, when there is no release) with the system `curl`; nothing is downloaded or installed.
//! All networking of this program is in this file; the core library has none.

use std::cmp::Ordering;
use std::fmt;
use std::process::Command;

const HOST: &str = "api.github.com";
const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
const CURRENT: &str = env!("CARGO_PKG_VERSION");

/// Runs the command and returns the process exit code.
pub fn run() -> i32 {
    println!(
        "Contacting {HOST} (GitHub will see your IP address). Nothing is downloaded or installed."
    );
    match newest(curl) {
        Ok(latest) => {
            println!("{}", verdict(CURRENT, latest));
            0
        }
        Err(e) => {
            eprintln!("check-update: {e}\nReleases: {REPOSITORY}/releases");
            1
        }
    }
}

fn verdict(current: &str, latest: Option<Version>) -> String {
    match latest {
        Some(v) if Version::parse(current).is_none_or(|c| v > c) => {
            format!("Version {v} is available: {REPOSITORY}/releases")
        }
        Some(_) => format!("You have the newest version ({current})."),
        None => format!("No published version found: {REPOSITORY}/releases"),
    }
}

fn api_base() -> String {
    REPOSITORY.replacen("https://github.com/", &format!("https://{HOST}/repos/"), 1)
}

/// The newest published version: from the releases, or from the tags if no release has one.
fn newest(get: impl Fn(&str) -> Result<String, String>) -> Result<Option<Version>, String> {
    let api = api_base();
    let releases = get(&format!("{api}/releases?per_page=20"))?;
    if let Some(v) = newest_in(&releases, "tag_name")? {
        return Ok(Some(v));
    }
    newest_in(&get(&format!("{api}/tags?per_page=30"))?, "name")
}

/// Highest version in a GitHub list, skipping drafts and names that are not versions.
fn newest_in(list: &str, key: &str) -> Result<Option<Version>, String> {
    let Some(Json::Arr(items)) = parse_json(list) else {
        return Err(format!("unexpected answer from {HOST}"));
    };
    Ok(items
        .iter()
        .filter(|item| !matches!(item.get("draft"), Some(Json::Bool(true))))
        .filter_map(|item| match item.get(key) {
            Some(Json::Str(tag)) => Version::parse(tag),
            _ => None,
        })
        .max())
}

/// HTTPS GET with the system `curl`; the answer stays in memory.
fn curl(url: &str) -> Result<String, String> {
    let agent = concat!(env!("CARGO_BIN_NAME"), "/", env!("CARGO_PKG_VERSION"));
    let out = Command::new("curl")
        .args([
            "--silent",
            "--show-error",
            "--location",
            "--proto",
            "=https",
        ])
        .args(["--max-time", "20", "--user-agent", agent])
        .args(["--header", "Accept: application/vnd.github+json"])
        .args(["--write-out", "\n%{http_code}", url])
        .output()
        .map_err(|e| format!("cannot run curl: {e}"))?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(format!("cannot reach {HOST} (offline?): {}", why.trim()));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    match text.rsplit_once('\n') {
        Some((body, "200")) => Ok(body.to_string()),
        Some((_, code @ ("403" | "429"))) => Err(format!(
            "{HOST} refused the request (HTTP {code}, often the rate limit); try again later"
        )),
        Some((_, code)) => Err(format!("{HOST} answered HTTP {code}")),
        None => Err(format!("unexpected answer from {HOST}")),
    }
}

/// A semantic version; pre-releases sort before the final release, numbers numerically.
#[derive(Debug, PartialEq, Eq)]
struct Version {
    core: [u64; 3],
    pre: Vec<Ident>,
}

/// One pre-release identifier. The variant order makes numbers sort before words.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Ident {
    Num(u64),
    Word(String),
}

impl Version {
    /// `v?N[.N[.N]][-pre][+build]`; anything else (say `engine-v1.0`) is not a version.
    fn parse(tag: &str) -> Option<Self> {
        let text = tag.strip_prefix('v').unwrap_or(tag);
        let text = text
            .split_once('+')
            .map_or(text, |(version, _build)| version);
        let (numbers, pre) = match text.split_once('-') {
            Some((numbers, pre)) => (numbers, Some(pre)),
            None => (text, None),
        };
        let mut core = [0; 3];
        for (i, number) in numbers.split('.').enumerate() {
            *core.get_mut(i)? = number.parse().ok()?;
        }
        let pre = match pre {
            None => Vec::new(),
            Some(pre) => pre.split('.').map(Ident::parse).collect::<Option<_>>()?,
        };
        Some(Self { core, pre })
    }
}

impl Ident {
    fn parse(text: &str) -> Option<Self> {
        let valid = |b: u8| b.is_ascii_alphanumeric() || b == b'-';
        if text.is_empty() || !text.bytes().all(valid) {
            return None;
        }
        Some(
            text.parse()
                .map_or_else(|_| Self::Word(text.into()), Self::Num),
        )
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.core
            .cmp(&other.core)
            .then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
                (false, false) => self.pre.cmp(&other.pre),
                // "has no pre-release" is the greater side: 1.0.0 is after 1.0.0-rc.1
                (mine, theirs) => mine.cmp(&theirs),
            })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [major, minor, patch] = self.core;
        write!(f, "{major}.{minor}.{patch}")?;
        for (i, ident) in self.pre.iter().enumerate() {
            f.write_str(if i == 0 { "-" } else { "." })?;
            match ident {
                Ident::Num(n) => write!(f, "{n}")?,
                Ident::Word(w) => f.write_str(w)?,
            }
        }
        Ok(())
    }
}

/// Just enough JSON to read GitHub's lists; anything malformed is rejected.
enum Json {
    Str(String),
    Bool(bool),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
    Other,
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
}

fn parse_json(text: &str) -> Option<Json> {
    let mut parser = Parser {
        rest: text,
        depth: 0,
    };
    let value = parser.value()?;
    parser.rest.trim().is_empty().then_some(value)
}

struct Parser<'a> {
    rest: &'a str,
    depth: u32,
}

impl Parser<'_> {
    fn eat(&mut self, token: char) -> bool {
        self.rest = self.rest.trim_start();
        match self.rest.strip_prefix(token) {
            Some(rest) => {
                self.rest = rest;
                true
            }
            None => false,
        }
    }

    fn value(&mut self) -> Option<Json> {
        self.depth += 1;
        if self.depth > 32 {
            return None;
        }
        let value = if self.eat('{') {
            self.object()?
        } else if self.eat('[') {
            self.array()?
        } else if self.eat('"') {
            Json::Str(self.string()?)
        } else {
            self.literal()?
        };
        self.depth -= 1;
        Some(value)
    }

    fn object(&mut self) -> Option<Json> {
        let mut fields = Vec::new();
        if self.eat('}') {
            return Some(Json::Obj(fields));
        }
        loop {
            if !self.eat('"') {
                return None;
            }
            let key = self.string()?;
            if !self.eat(':') {
                return None;
            }
            fields.push((key, self.value()?));
            if self.eat('}') {
                return Some(Json::Obj(fields));
            }
            if !self.eat(',') {
                return None;
            }
        }
    }

    fn array(&mut self) -> Option<Json> {
        let mut items = Vec::new();
        if self.eat(']') {
            return Some(Json::Arr(items));
        }
        loop {
            items.push(self.value()?);
            if self.eat(']') {
                return Some(Json::Arr(items));
            }
            if !self.eat(',') {
                return None;
            }
        }
    }

    /// The rest of a string whose opening quote is already consumed.
    fn string(&mut self) -> Option<String> {
        let mut out = String::new();
        let mut chars = self.rest.char_indices();
        while let Some((i, c)) = chars.next() {
            match c {
                '"' => {
                    self.rest = &self.rest[i + 1..];
                    return Some(out);
                }
                '\\' => match chars.next()?.1 {
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    'b' => out.push('\u{8}'),
                    'f' => out.push('\u{c}'),
                    'u' => {
                        let hex: String = (0..4)
                            .map(|_| chars.next().map(|(_, c)| c))
                            .collect::<Option<_>>()?;
                        let code = u32::from_str_radix(&hex, 16).ok()?;
                        out.push(char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER));
                    }
                    escaped @ ('"' | '\\' | '/') => out.push(escaped),
                    _ => return None,
                },
                c => out.push(c),
            }
        }
        None
    }

    /// `true`, `false`, `null` or a number.
    fn literal(&mut self) -> Option<Json> {
        let end = self.rest.find([',', '}', ']']).unwrap_or(self.rest.len());
        let value = match self.rest[..end].trim() {
            "true" => Json::Bool(true),
            "false" => Json::Bool(false),
            "null" => Json::Other,
            number => {
                number.parse::<f64>().ok()?;
                Json::Other
            }
        };
        self.rest = &self.rest[end..];
        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RELEASES: &str = r#"[
      {"tag_name": "v9.9.9", "draft": true, "prerelease": false, "body": null},
      {"tag_name": "engine-v5.0.0", "draft": false, "prerelease": false},
      {"tag_name": "v0.1.0-alpha.10", "draft": false, "prerelease": true, "id": 12,
       "author": {"login": "x"}, "assets": [],
       "body": "say \"tag_name\": \"v7.0.0\"\r\n\u2014 ăîșț"},
      {"tag_name": "v0.1.0-alpha.9", "draft": false, "prerelease": true}
    ]"#;

    const TAGS: &str = r#"[{"name": "engine-v3.0.0"}, {"name": "v0.1.0-alpha.1",
      "commit": {"sha": "abc", "url": "https://example.invalid"}}]"#;

    fn v(text: &str) -> Version {
        Version::parse(text).expect(text)
    }

    #[test]
    fn versions_order_by_semver() {
        let ordered = [
            "0.1.0-alpha",
            "0.1.0-alpha.1",
            "0.1.0-alpha.9",
            "v0.1.0-alpha.10",
            "0.1.0-alpha.beta",
            "0.1.0-beta",
            "0.1.0-rc.1",
            "0.1.0",
            "0.1.1",
            "0.2.0-alpha.1",
            "0.10.0",
            "1.0",
        ];
        for pair in ordered.windows(2) {
            assert!(v(pair[0]) < v(pair[1]), "{pair:?}");
        }
        assert_eq!(v("v1.2.3+build.7"), v("1.2.3"));
        assert_eq!(v("v0.1.0-alpha.10").to_string(), "0.1.0-alpha.10");
    }

    #[test]
    fn only_version_like_names_count() {
        for name in [
            "engine-v1.0.0",
            "latest",
            "v",
            "vnext",
            "1.x",
            "1.2.3.4",
            "1.0.0-",
        ] {
            assert!(Version::parse(name).is_none(), "{name}");
        }
    }

    #[test]
    fn newest_release_skips_drafts_and_other_tags() {
        let get = |url: &str| {
            assert!(url.ends_with("/releases?per_page=20"), "{url}");
            Ok(RELEASES.to_string())
        };
        assert_eq!(newest(get), Ok(Some(v("0.1.0-alpha.10"))));
    }

    #[test]
    fn tags_are_read_when_there_is_no_release() {
        let get = |url: &str| {
            Ok(if url.ends_with("/releases?per_page=20") {
                "[]".to_string()
            } else {
                assert!(url.ends_with("/tags?per_page=30"), "{url}");
                TAGS.to_string()
            })
        };
        assert_eq!(newest(get), Ok(Some(v("0.1.0-alpha.1"))));
        assert_eq!(newest(|_| Ok("[]".to_string())), Ok(None));
    }

    #[test]
    fn failures_are_errors() {
        assert_eq!(
            newest(|_| Err("offline".to_string())),
            Err("offline".to_string())
        );
        let deep = "[".repeat(100_000);
        for bad in [
            r#"{"message": "Not Found"}"#,
            "<html>",
            "[{",
            "[1] x",
            "",
            &deep,
        ] {
            assert!(newest(|_| Ok(bad.to_string())).is_err(), "{bad:.20}");
        }
    }

    #[test]
    fn verdict_names_a_newer_version_only() {
        let newer = verdict("0.1.0-alpha.9", Some(v("0.1.0-alpha.10")));
        assert!(newer.starts_with("Version 0.1.0-alpha.10 is available: https://github.com/"));
        assert!(newer.ends_with("/releases"));
        for latest in ["0.1.0-alpha.10", "0.1.0-alpha.1"] {
            assert!(verdict("0.1.0-alpha.10", Some(v(latest))).contains("newest version"));
        }
        assert!(verdict("0.1.0", None).starts_with("No published version"));
    }

    #[test]
    fn api_address_comes_from_the_package_repository() {
        assert!(api_base().starts_with("https://api.github.com/repos/chiuta/"));
    }
}
