// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

//! Lookup of native-speaker pronunciations from free, public databases.
//!
//! Sources (no API key required):
//! - English Wiktionary: `{{audio|..}}` and `{{IPA|..}}` templates, plus the
//!   list of files embedded in the page.
//! - Wikimedia Commons: resolves file names to download URLs, licence and
//!   author (needed for attribution, as most recordings are CC BY-SA).
//! - Lingua Libre (hosted on Commons): crowd-sourced recordings named
//!   `LL-Q<id> (<iso639-3>)-<speaker>-<word>.wav`, used as a fallback.
//!
//! All of this lives in the Rust core so that every frontend (desktop,
//! AnkiDroid, future unified UI) gets the same behaviour.

use std::collections::HashSet;
use std::sync::LazyLock;
use std::time::Duration;

use regex::Regex;
use reqwest::Client;
use reqwest::Url;
use serde::Deserialize;

use crate::error::Result;
use crate::invalid_input;
use crate::text::strip_html;

const WIKTIONARY_API: &str = "https://en.wiktionary.org/w/api.php";
const COMMONS_API: &str = "https://commons.wikimedia.org/w/api.php";
/// Wikimedia asks automated clients to send a descriptive user agent.
const USER_AGENT: &str = "AnkiMaxPro/0.1 (pronunciation lookup; based on Anki)";
const AUDIO_EXTENSIONS: &[&str] = &[".ogg", ".oga", ".mp3", ".wav", ".opus", ".flac", ".webm"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PronunciationSource {
    Wiktionary,
    LinguaLibre,
}

impl PronunciationSource {
    pub fn as_str(self) -> &'static str {
        match self {
            PronunciationSource::Wiktionary => "wiktionary",
            PronunciationSource::LinguaLibre => "lingualibre",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PronunciationAudio {
    /// Commons file title, without the `File:` prefix.
    pub file_title: String,
    /// Direct URL to the original upload.
    pub url: String,
    /// URL of the MP3 transcode Commons generates (better playback support on
    /// iOS/older devices). Equal to `url` when the original is already MP3.
    pub mp3_url: String,
    /// Commons description page, for attribution.
    pub page_url: String,
    pub license: String,
    pub author: String,
    pub source: PronunciationSource,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PronunciationLookup {
    pub audio: Vec<PronunciationAudio>,
    pub ipa: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct PronunciationQuery {
    pub word: String,
    /// ISO 639-1 (or Wiktionary) language code, eg `en`, `es`, `fr`. Region
    /// suffixes like `en-US` are accepted and ignored.
    pub lang: String,
    pub max_results: usize,
}

impl PronunciationQuery {
    fn normalized(&self) -> Result<(String, String)> {
        let word = self.word.trim();
        if word.is_empty() {
            invalid_input!("word must not be empty");
        }
        let lang = normalize_lang(&self.lang);
        if lang.is_empty() {
            invalid_input!("language must not be empty");
        }
        Ok((word.to_string(), lang))
    }
}

/// Look up pronunciations for a word. Network errors in the fallback source
/// are ignored so that a partial result is still returned.
pub async fn lookup_pronunciation(
    client: &Client,
    query: &PronunciationQuery,
) -> Result<PronunciationLookup> {
    let (word, lang) = query.normalized()?;
    let max = query.max_results.max(1);

    let page = fetch_wiktionary_page(client, &word).await?;
    let (mut files, ipa) = match &page {
        Some(page) => {
            let wikitext = parse_wikitext(&page.wikitext, &lang);
            let mut files = wikitext.audio_files;
            for image in &page.images {
                if is_audio_file(image) && file_matches_lang(image, &lang) {
                    files.push(image.clone());
                }
            }
            (files, wikitext.ipa)
        }
        None => (vec![], vec![]),
    };
    dedupe_files(&mut files);

    let mut tagged: Vec<(String, PronunciationSource)> = files
        .into_iter()
        .map(|f| {
            let source = if is_lingua_libre_file(&f) {
                PronunciationSource::LinguaLibre
            } else {
                PronunciationSource::Wiktionary
            };
            (f, source)
        })
        .collect();

    if tagged.len() < max {
        if let Some(iso3) = iso639_3(&lang) {
            if let Ok(extra) = search_lingua_libre(client, &word, iso3).await {
                for file in extra {
                    if !tagged.iter().any(|(f, _)| same_file(f, &file)) {
                        tagged.push((file, PronunciationSource::LinguaLibre));
                    }
                }
            }
        }
    }
    tagged.truncate(max);

    let audio = resolve_commons_files(client, &tagged).await?;
    Ok(PronunciationLookup { audio, ipa })
}

/// Download one recording, preferring the MP3 transcode when asked to.
/// Returns (desired media filename, bytes).
pub async fn download_pronunciation(
    client: &Client,
    audio: &PronunciationAudio,
    prefer_mp3: bool,
) -> Result<(String, Vec<u8>)> {
    if prefer_mp3 && audio.mp3_url != audio.url {
        if let Ok(data) = get_bytes(client, &audio.mp3_url).await {
            return Ok((mp3_filename(&audio.file_title), data));
        }
    }
    let data = get_bytes(client, &audio.url).await?;
    Ok((audio.file_title.replace(' ', "_"), data))
}

async fn get_bytes(client: &Client, url: &str) -> Result<Vec<u8>> {
    let url = match Url::parse(url) {
        Ok(url) => url,
        Err(e) => invalid_input!("invalid url: {e}"),
    };
    let resp = send_with_retry(client, url, Duration::from_secs(30)).await?;
    Ok(resp.bytes().await?.to_vec())
}

async fn get_json<T: for<'de> Deserialize<'de>>(
    client: &Client,
    base: &str,
    params: &[(&str, &str)],
) -> Result<T> {
    let url = match Url::parse_with_params(base, params) {
        Ok(url) => url,
        Err(e) => invalid_input!("invalid url: {e}"),
    };
    let resp = send_with_retry(client, url, Duration::from_secs(20)).await?;
    Ok(resp.json().await?)
}

/// Wikimedia rate-limits bursts with 429; wait briefly and retry a couple of
/// times before giving up.
async fn send_with_retry(
    client: &Client,
    url: Url,
    timeout: Duration,
) -> Result<reqwest::Response> {
    const RETRIES: u32 = 2;
    let mut attempt = 0;
    loop {
        let resp = client
            .get(url.clone())
            .header(reqwest::header::USER_AGENT, USER_AGENT)
            .timeout(timeout)
            .send()
            .await?;
        if resp.status() != reqwest::StatusCode::TOO_MANY_REQUESTS || attempt >= RETRIES {
            return Ok(resp.error_for_status()?);
        }
        attempt += 1;
        let wait_secs = resp
            .headers()
            .get(reqwest::header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(attempt as u64)
            .min(5);
        tokio::time::sleep(Duration::from_secs(wait_secs)).await;
    }
}

// Wiktionary
//----------------------------------------------------------------------

struct WiktionaryPage {
    wikitext: String,
    images: Vec<String>,
}

#[derive(Deserialize)]
struct ParseResponse {
    parse: Option<ParseBody>,
}

#[derive(Deserialize)]
struct ParseBody {
    #[serde(default)]
    wikitext: String,
    #[serde(default)]
    images: Vec<String>,
}

async fn fetch_wiktionary_page(client: &Client, word: &str) -> Result<Option<WiktionaryPage>> {
    let resp: ParseResponse = get_json(
        client,
        WIKTIONARY_API,
        &[
            ("action", "parse"),
            ("page", word),
            ("prop", "wikitext|images"),
            ("redirects", "1"),
            ("format", "json"),
            ("formatversion", "2"),
        ],
    )
    .await?;
    // A missing page returns an `error` object instead of `parse`.
    Ok(resp.parse.map(|p| WiktionaryPage {
        wikitext: p.wikitext,
        images: p.images,
    }))
}

#[derive(Debug, Default, PartialEq, Eq)]
struct WikitextPronunciation {
    audio_files: Vec<String>,
    ipa: Vec<String>,
}

static TEMPLATE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\{\{\s*(?i:(audio|ipa))\s*\|([^{}]*)\}\}").unwrap());

/// Extract `{{audio|lang|File.ogg|..}}` and `{{IPA|lang|/../|..}}` templates
/// for the given language.
fn parse_wikitext(wikitext: &str, lang: &str) -> WikitextPronunciation {
    let mut out = WikitextPronunciation::default();
    for caps in TEMPLATE_RE.captures_iter(wikitext) {
        let kind = caps[1].to_ascii_lowercase();
        let mut params = caps[2]
            .split('|')
            .map(str::trim)
            .filter(|p| !p.contains('='));
        let Some(tmpl_lang) = params.next() else {
            continue;
        };
        if !tmpl_lang.eq_ignore_ascii_case(lang) {
            continue;
        }
        match kind.as_str() {
            "audio" => {
                if let Some(file) = params.next().filter(|f| !f.is_empty()) {
                    out.audio_files.push(file.to_string());
                }
            }
            _ => {
                for ipa in params.filter(|p| !p.is_empty()) {
                    if !out.ipa.iter().any(|existing| existing == ipa) {
                        out.ipa.push(ipa.to_string());
                    }
                }
            }
        }
    }
    out
}

fn is_audio_file(name: &str) -> bool {
    let lower = name.to_lowercase();
    AUDIO_EXTENSIONS.iter().any(|ext| lower.ends_with(ext))
}

fn is_lingua_libre_file(name: &str) -> bool {
    name.trim_start_matches("File:").starts_with("LL-Q")
}

/// Commons audio naming conventions: `Es-hola.ogg`, `En-us-hello.ogg`,
/// `LL-Q1321 (spa)-Speaker-hola.wav`.
fn file_matches_lang(name: &str, lang: &str) -> bool {
    let name = name.trim_start_matches("File:").to_lowercase();
    if name.starts_with(&format!("{lang}-")) {
        return true;
    }
    if let Some(iso3) = iso639_3(lang) {
        if name.starts_with("ll-q") && name.contains(&format!("({iso3})-")) {
            return true;
        }
    }
    false
}

fn same_file(a: &str, b: &str) -> bool {
    normalize_file_title(a).eq_ignore_ascii_case(&normalize_file_title(b))
}

fn normalize_file_title(name: &str) -> String {
    name.trim()
        .trim_start_matches("File:")
        .trim_start_matches("file:")
        .replace('_', " ")
}

fn dedupe_files(files: &mut Vec<String>) {
    let mut seen = HashSet::new();
    files.retain(|f| seen.insert(normalize_file_title(f).to_lowercase()));
}

fn normalize_lang(lang: &str) -> String {
    lang.trim()
        .split(['-', '_'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
}

/// ISO 639-3 codes used by Lingua Libre file names.
fn iso639_3(lang: &str) -> Option<&'static str> {
    Some(match lang {
        "ar" => "ara",
        "ca" => "cat",
        "cs" => "ces",
        "de" => "deu",
        "el" => "ell",
        "en" => "eng",
        "eo" => "epo",
        "es" => "spa",
        "eu" => "eus",
        "fa" => "fas",
        "fi" => "fin",
        "fr" => "fra",
        "he" => "heb",
        "hi" => "hin",
        "hu" => "hun",
        "id" => "ind",
        "it" => "ita",
        "ja" => "jpn",
        "ko" => "kor",
        "nl" => "nld",
        "pl" => "pol",
        "pt" => "por",
        "ro" => "ron",
        "ru" => "rus",
        "sv" => "swe",
        "tr" => "tur",
        "uk" => "ukr",
        "vi" => "vie",
        "zh" => "cmn",
        _ => return None,
    })
}

// Lingua Libre (via Commons search)
//----------------------------------------------------------------------

#[derive(Deserialize)]
struct SearchResponse {
    query: Option<SearchQuery>,
}

#[derive(Deserialize)]
struct SearchQuery {
    #[serde(default)]
    search: Vec<SearchHit>,
}

#[derive(Deserialize)]
struct SearchHit {
    title: String,
}

async fn search_lingua_libre(client: &Client, word: &str, iso3: &str) -> Result<Vec<String>> {
    let search = format!("intitle:\"LL-Q\" intitle:\"({iso3})\" intitle:\"{word}\"");
    let resp: SearchResponse = get_json(
        client,
        COMMONS_API,
        &[
            ("action", "query"),
            ("list", "search"),
            ("srnamespace", "6"),
            ("srlimit", "20"),
            ("srsearch", &search),
            ("format", "json"),
            ("formatversion", "2"),
        ],
    )
    .await?;
    Ok(resp
        .query
        .map(|q| q.search)
        .unwrap_or_default()
        .into_iter()
        .map(|hit| hit.title)
        .filter(|title| lingua_libre_title_matches(title, word, iso3))
        .collect())
}

/// Search is fuzzy, so make sure the title is exactly a recording of `word`.
fn lingua_libre_title_matches(title: &str, word: &str, iso3: &str) -> bool {
    let title = normalize_file_title(title);
    if !title.starts_with("LL-Q") || !title.contains(&format!("({iso3})-")) {
        return false;
    }
    let Some(stem) = title.rsplit_once('.').map(|(stem, _)| stem) else {
        return false;
    };
    let suffix = format!("-{}", word.replace('_', " "));
    stem.to_lowercase().ends_with(&suffix.to_lowercase())
}

// Commons file metadata
//----------------------------------------------------------------------

#[derive(Deserialize)]
struct ImageInfoResponse {
    query: Option<ImageInfoQuery>,
}

#[derive(Deserialize)]
struct ImageInfoQuery {
    #[serde(default)]
    pages: Vec<ImageInfoPage>,
}

#[derive(Deserialize)]
struct ImageInfoPage {
    title: String,
    #[serde(default)]
    missing: bool,
    #[serde(default)]
    imageinfo: Vec<ImageInfo>,
}

#[derive(Deserialize)]
struct ImageInfo {
    url: String,
    #[serde(default)]
    descriptionurl: String,
    #[serde(default)]
    extmetadata: Option<ExtMetadata>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct ExtMetadata {
    license_short_name: Option<MetaValue>,
    artist: Option<MetaValue>,
}

#[derive(Deserialize)]
struct MetaValue {
    value: String,
}

async fn resolve_commons_files(
    client: &Client,
    files: &[(String, PronunciationSource)],
) -> Result<Vec<PronunciationAudio>> {
    if files.is_empty() {
        return Ok(vec![]);
    }
    let titles = files
        .iter()
        .map(|(f, _)| format!("File:{}", normalize_file_title(f)))
        .collect::<Vec<_>>()
        .join("|");
    let resp: ImageInfoResponse = get_json(
        client,
        COMMONS_API,
        &[
            ("action", "query"),
            ("titles", &titles),
            ("prop", "imageinfo"),
            ("iiprop", "url|extmetadata"),
            ("iiextmetadatafilter", "LicenseShortName|Artist"),
            ("format", "json"),
            ("formatversion", "2"),
        ],
    )
    .await?;
    let pages = resp.query.map(|q| q.pages).unwrap_or_default();
    Ok(build_audio_list(files, pages))
}

/// Keep the order of `files`, dropping any that Commons doesn't know about.
fn build_audio_list(
    files: &[(String, PronunciationSource)],
    pages: Vec<ImageInfoPage>,
) -> Vec<PronunciationAudio> {
    files
        .iter()
        .filter_map(|(file, source)| {
            let page = pages
                .iter()
                .find(|p| !p.missing && same_file(&p.title, file))?;
            let info = page.imageinfo.first()?;
            // Commons appends tracking parameters; drop them.
            let url = info.url.split('?').next().unwrap_or_default().to_string();
            let meta = info.extmetadata.as_ref();
            let license = meta
                .and_then(|m| m.license_short_name.as_ref())
                .map(|v| strip_html(&v.value).trim().to_string())
                .unwrap_or_default();
            let author = meta
                .and_then(|m| m.artist.as_ref())
                .map(|v| strip_html(&v.value).trim().to_string())
                .unwrap_or_default();
            Some(PronunciationAudio {
                file_title: normalize_file_title(&page.title),
                mp3_url: mp3_transcode_url(&url),
                url,
                page_url: info.descriptionurl.clone(),
                license,
                author,
                source: *source,
            })
        })
        .collect()
}

/// Commons serves MP3 transcodes of audio uploads at
/// `.../commons/transcoded/a/ab/Name.ogg/Name.ogg.mp3`.
fn mp3_transcode_url(url: &str) -> String {
    const MARKER: &str = "/wikipedia/commons/";
    if url.to_lowercase().ends_with(".mp3") || !url.contains(MARKER) {
        return url.to_string();
    }
    let Some(name) = url.rsplit('/').next() else {
        return url.to_string();
    };
    let transcoded = url.replacen(MARKER, "/wikipedia/commons/transcoded/", 1);
    format!("{transcoded}/{name}.mp3")
}

fn mp3_filename(file_title: &str) -> String {
    let base = file_title.replace(' ', "_");
    match base.rsplit_once('.') {
        Some((stem, _)) => format!("{stem}.mp3"),
        None => format!("{base}.mp3"),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn wikitext_templates() {
        let text = r#"
==English==
===Pronunciation===
* {{IPA|en|/həˈləʊ/|/hɛˈləʊ/|a=RP}}
* {{audio|en|en-us-hello.ogg|a=US}}
==Spanish==
* {{audio|es|Es-hello.ogg}}
* {{IPA|es|/ˈxelo/}}
"#;
        let en = parse_wikitext(text, "en");
        assert_eq!(en.audio_files, vec!["en-us-hello.ogg"]);
        assert_eq!(en.ipa, vec!["/həˈləʊ/", "/hɛˈləʊ/"]);
        let es = parse_wikitext(text, "es");
        assert_eq!(es.audio_files, vec!["Es-hello.ogg"]);
        assert_eq!(es.ipa, vec!["/ˈxelo/"]);
        assert_eq!(parse_wikitext(text, "fr"), WikitextPronunciation::default());
    }

    #[test]
    fn language_matching() {
        assert!(file_matches_lang("Es-hola.ogg", "es"));
        assert!(file_matches_lang("File:En-us-hello.ogg", "en"));
        assert!(file_matches_lang("LL-Q1321 (spa)-Foo-hola.wav", "es"));
        assert!(!file_matches_lang("LL-Q1321 (spa)-Foo-hola.wav", "en"));
        assert!(!file_matches_lang("Estonia-flag.ogg", "es"));
        assert_eq!(normalize_lang(" en-US "), "en");
        assert_eq!(normalize_lang("pt_BR"), "pt");
    }

    #[test]
    fn lingua_libre_titles() {
        assert!(lingua_libre_title_matches(
            "File:LL-Q1321 (spa)-Millars-hola.wav",
            "hola",
            "spa"
        ));
        assert!(!lingua_libre_title_matches(
            "File:LL-Q1321 (spa)-Millars-holanda.wav",
            "hola",
            "spa"
        ));
        assert!(!lingua_libre_title_matches(
            "File:LL-Q150 (fra)-X-hola.wav",
            "hola",
            "spa"
        ));
    }

    #[test]
    fn files_are_deduped() {
        let mut files = vec![
            "Es-hola.ogg".to_string(),
            "File:Es hola.ogg".to_string(),
            "es-hola.ogg".to_string(),
            "Es-adiós.ogg".to_string(),
        ];
        dedupe_files(&mut files);
        // "Es-hola" vs "Es hola" differ in the hyphen, so both stay.
        assert_eq!(
            files,
            vec!["Es-hola.ogg", "File:Es hola.ogg", "Es-adiós.ogg"]
        );
    }

    #[test]
    fn mp3_transcodes() {
        assert_eq!(
            mp3_transcode_url("https://upload.wikimedia.org/wikipedia/commons/a/ab/Es-hola.ogg"),
            "https://upload.wikimedia.org/wikipedia/commons/transcoded/a/ab/Es-hola.ogg/Es-hola.ogg.mp3"
        );
        let mp3 = "https://upload.wikimedia.org/wikipedia/commons/a/ab/X.mp3";
        assert_eq!(mp3_transcode_url(mp3), mp3);
        assert_eq!(
            mp3_filename("LL-Q1321 (spa)-A-hola.wav"),
            "LL-Q1321_(spa)-A-hola.mp3"
        );
    }

    #[test]
    fn commons_metadata() {
        let json = r#"{"query":{"pages":[
            {"title":"File:Es-hola.ogg","imageinfo":[{
                "url":"https://upload.wikimedia.org/wikipedia/commons/a/ab/Es-hola.ogg?utm_source=commons.wikimedia.org",
                "descriptionurl":"https://commons.wikimedia.org/wiki/File:Es-hola.ogg",
                "extmetadata":{
                    "LicenseShortName":{"value":"CC BY-SA 3.0"},
                    "Artist":{"value":"<a href=\"x\">Some User</a>"}
                }}]},
            {"title":"File:Missing.ogg","missing":true}
        ]}}"#;
        let resp: ImageInfoResponse = serde_json::from_str(json).unwrap();
        let files = vec![
            ("Missing.ogg".to_string(), PronunciationSource::Wiktionary),
            ("Es-hola.ogg".to_string(), PronunciationSource::Wiktionary),
        ];
        let audio = build_audio_list(&files, resp.query.unwrap().pages);
        assert_eq!(audio.len(), 1);
        assert_eq!(audio[0].file_title, "Es-hola.ogg");
        assert_eq!(audio[0].license, "CC BY-SA 3.0");
        assert_eq!(audio[0].author, "Some User");
        assert_eq!(
            audio[0].url,
            "https://upload.wikimedia.org/wikipedia/commons/a/ab/Es-hola.ogg"
        );
        assert!(audio[0].mp3_url.ends_with("Es-hola.ogg/Es-hola.ogg.mp3"));
    }

    /// Hits the real Wikimedia APIs: `cargo test -p anki live_lookup --
    /// --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn live_lookup() {
        let client = Client::new();
        for (word, lang) in [("hola", "es"), ("hello", "en"), ("bonjour", "fr")] {
            let query = PronunciationQuery {
                word: word.into(),
                lang: lang.into(),
                max_results: 3,
            };
            let found = lookup_pronunciation(&client, &query).await.unwrap();
            println!("{word} ({lang}): {found:#?}");
            assert!(!found.audio.is_empty(), "no audio for {word}");
            // Download only once, to stay well clear of Wikimedia rate limits.
            if word == "hola" {
                let (name, data) = download_pronunciation(&client, &found.audio[0], true)
                    .await
                    .unwrap();
                println!("downloaded {name}: {} bytes", data.len());
                assert!(data.len() > 1000);
            }
        }
    }
}
