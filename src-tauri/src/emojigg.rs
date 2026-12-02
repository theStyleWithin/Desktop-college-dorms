//! Browsing emoji.gg and saving what you like into your own library.
//!
//! emoji.gg publishes its list of emoji through a public API (`https://emoji.gg/api`), which says it is there "for 3rd party developers to extend our
//! service, not replicate it". So this never bundles or republishes that list: it fetches it only when the person opens the browser, keeps a copy on this
//! device for a day (so it isn't fetched again at every search), shows each picture with its creator's name and a link back, and saves a picture only when
//! the person presses Save. The pictures belong to their creators. Nothing about the person is sent: the requests carry only a generic app name.
//!
//! The page never talks to emoji.gg itself (its rules don't allow other sites' addresses): previews and saves go through here, and only for pictures
//! in the list, never for an address the page makes up.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use tauri::{Manager, State};

use crate::commands::{e, owner};
use crate::db;
use crate::emoji::{add_emoji_core, EmojiOut, NewEmoji};
use crate::Shared;

type R<T> = Result<T, String>;

/// How long the list is kept before it is fetched again, how many pictures a page shows, and the biggest list and picture that are accepted.
const KEEP_FOR: Duration = Duration::from_secs(24 * 3600);
const PAGE: usize = 60;
const MAX_LIST_BYTES: usize = 24 * 1024 * 1024;
const MAX_PREVIEW_BYTES: usize = 4 * 1024 * 1024;
const MAX_SAVE_BYTES: usize = 8 * 1024 * 1024;
/// Previews are kept for a few days, then cleared away.
const PREVIEW_DAYS: u64 = 3;
/// The category emoji.gg files its adult pictures under: hidden unless the person asks for them.
const ADULT: u32 = 9;

/// emoji.gg's categories (the names its own API gives), used when the list names a number this doesn't know.
const CATEGORIES: [(u32, &str); 23] = [
    (1, "Original Style"), (2, "TV / Movie"), (3, "Meme"), (4, "Anime"), (5, "Celebrity"), (6, "Blobs"), (7, "Thinking"), (8, "Animated"), (9, "Adult (18+)"), (10, "Gaming"),
    (11, "Letters"), (12, "Other"), (13, "Pepe"), (14, "Logos"), (15, "Cute"), (16, "Utility"), (17, "Animals"), (18, "Recolors"), (19, "Flags"), (20, "Hearts"),
    (21, "Pixel Art"), (22, "Reactions"), (23, "Aesthetic"),
];

/// Where emoji.gg is (tests point this at a stand-in).
fn base() -> String { std::env::var("DORMS_EMOJIGG_BASE").unwrap_or_else(|_| "https://emoji.gg".into()) }

#[derive(Deserialize, Default)]
#[serde(default)]
struct Raw { id: u64, title: String, slug: String, image: String, category: u32, faves: u32, submitted_by: String }

#[derive(Clone, Serialize)]
pub struct GgItem {
    pub id: u64,
    pub title: String,
    pub slug: String,
    /// Who made it.
    pub by: String,
    pub category: u32,
    pub animated: bool,
    pub faves: u32,
    /// Already in the library (saved from here before).
    pub saved: bool,
    #[serde(skip)]
    pub image: String,
}

#[derive(Serialize)]
pub struct GgCategory { pub id: u32, pub name: String, pub count: usize }

#[derive(Serialize)]
pub struct GgSearch {
    pub items: Vec<GgItem>,
    pub total: usize,
    pub page: usize,
    pub pages: usize,
    pub categories: Vec<GgCategory>,
    /// When the list was fetched (milliseconds), so the screen can say how fresh it is.
    pub fetched_at: i64,
    /// Where to look at a picture on the site, and who to credit.
    pub site: String,
}

struct Catalog { at: i64, items: Vec<GgItem> }
fn cache() -> &'static Mutex<Option<Arc<Catalog>>> { static C: OnceLock<Mutex<Option<Arc<Catalog>>>> = OnceLock::new(); C.get_or_init(|| Mutex::new(None)) }

fn parse_list(bytes: &[u8]) -> R<Vec<GgItem>> {
    let raw: Vec<Raw> = serde_json::from_slice(bytes).map_err(|_| "emoji.gg sent back a list I can't read.".to_string())?;
    Ok(raw.into_iter().filter(|r| r.id > 0 && !r.image.is_empty()).map(|r| {
        let animated = r.image.split('?').next().unwrap_or("").to_lowercase().ends_with(".gif");
        let by: String = r.submitted_by.chars().filter(|c| !c.is_control()).take(60).collect();
        GgItem { id: r.id, title: r.title.chars().filter(|c| !c.is_control()).take(80).collect(), slug: r.slug, by, category: r.category, animated, faves: r.faves, saved: false, image: r.image }
    }).collect())
}

fn cache_dir(st: &Shared) -> std::path::PathBuf { st.data_dir.join("cache") }

fn age_ok(path: &std::path::Path, max: Duration) -> bool {
    std::fs::metadata(path).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).map_or(false, |a| a < max)
}

/// The list: from memory, or from the copy on this device if it is under a day old, or from emoji.gg (and the old copy if emoji.gg can't be reached).
async fn catalog(st: &Shared, refresh: bool) -> R<Arc<Catalog>> {
    if !refresh {
        if let Some(c) = cache().lock().unwrap().as_ref() { if (db::now() - c.at) < KEEP_FOR.as_millis() as i64 { return Ok(c.clone()); } }
    }
    let file = cache_dir(st).join("emojigg-list.json");
    if !refresh && age_ok(&file, KEEP_FOR) {
        if let Some(c) = std::fs::read(&file).ok().and_then(|b| parse_list(&b).ok()) {
            let at = std::fs::metadata(&file).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(db::now(), |d| d.as_millis() as i64);
            let c = Arc::new(Catalog { at, items: c });
            *cache().lock().unwrap() = Some(c.clone());
            return Ok(c);
        }
    }
    let fetched = fetch_list(st).await;
    match fetched {
        Ok(bytes) => {
            let items = parse_list(&bytes)?;
            let _ = std::fs::create_dir_all(cache_dir(st));
            let _ = std::fs::write(&file, &bytes);
            let c = Arc::new(Catalog { at: db::now(), items });
            *cache().lock().unwrap() = Some(c.clone());
            Ok(c)
        }
        Err(msg) => {
            // can't reach it: an older copy is better than nothing
            if let Some(items) = std::fs::read(&file).ok().and_then(|b| parse_list(&b).ok()) {
                let c = Arc::new(Catalog { at: 0, items });
                *cache().lock().unwrap() = Some(c.clone());
                return Ok(c);
            }
            Err(msg)
        }
    }
}

async fn fetch_list(st: &Shared) -> R<Vec<u8>> {
    let mut resp = st.http.get(format!("{}/api", base())).header("User-Agent", "DesktopCollegeDorms").timeout(Duration::from_secs(60)).send().await
        .map_err(|x| if x.is_timeout() { "emoji.gg took too long to answer.".to_string() } else { format!("I couldn't reach emoji.gg: {}", x.without_url()) })?;
    if !resp.status().is_success() { return Err(format!("emoji.gg said no ({}).", resp.status().as_u16())); }
    let mut bytes: Vec<u8> = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(|x| format!("The download from emoji.gg stopped: {}", x.without_url()))? {
        if bytes.len() + chunk.len() > MAX_LIST_BYTES { return Err("emoji.gg's list is bigger than I expected, so I stopped.".into()); }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

/// Only pictures from emoji.gg itself (or, in tests, from the stand-in), and only over https.
pub fn image_url_ok(url: &str, base: &str) -> bool {
    let (Ok(u), Ok(b)) = (reqwest::Url::parse(url), reqwest::Url::parse(base)) else { return false };
    if !u.username().is_empty() || u.password().is_some() { return false; }
    let host = u.host_str().unwrap_or("");
    if b.host_str() != Some("emoji.gg") { return u.scheme() == b.scheme() && u.host_str() == b.host_str() && u.port() == b.port(); }   // a stand-in for tests
    u.scheme() == "https" && (host == "emoji.gg" || host.ends_with(".emoji.gg"))
}

fn category_name(id: u32) -> String { CATEGORIES.iter().find(|c| c.0 == id).map(|c| c.1.to_string()).unwrap_or_else(|| format!("Category {id}")) }

/// Filters and orders the list. `sort` is `popular` (most liked first), `new` or `name`.
#[allow(clippy::too_many_arguments)]
pub fn filter<'a>(items: &'a [GgItem], query: &str, category: Option<u32>, animated: Option<bool>, adult: bool, sort: &str) -> Vec<&'a GgItem> {
    let q = query.trim().to_lowercase();
    let mut v: Vec<&GgItem> = items.iter().filter(|i| (adult || i.category != ADULT)
        && category.map_or(true, |c| i.category == c)
        && animated.map_or(true, |a| i.animated == a)
        && (q.is_empty() || i.title.to_lowercase().contains(&q) || i.slug.to_lowercase().contains(&q))).collect();
    match sort {
        "new" => v.sort_by(|a, b| b.id.cmp(&a.id)),
        "name" => v.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()).then(a.id.cmp(&b.id))),
        _ => v.sort_by(|a, b| b.faves.cmp(&a.faves).then(b.id.cmp(&a.id))),
    }
    v
}

/// Searches the list (fetching it first if this device doesn't have a fresh copy). Pictures shown as `saved` are already in the library.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn emojigg_search(state: State<'_, Shared>, query: String, category: Option<u32>, animated: Option<bool>, adult: bool, sort: String, page: usize, refresh: bool) -> R<GgSearch> {
    let st: Shared = state.inner().clone();
    let o = owner(&st)?;
    let cat = catalog(&st, refresh).await?;
    let saved: HashSet<u64> = db::list_emoji(&st.db.lock().unwrap(), &o).map_err(e)?.iter().filter_map(|i| i.credit.strip_prefix("emoji.gg #").and_then(|r| r.split(' ').next()).and_then(|n| n.parse().ok())).collect();
    let all = filter(&cat.items, &query, category, animated, adult, &sort);
    let total = all.len();
    let pages = ((total + PAGE - 1) / PAGE).max(1);
    let page = page.min(pages - 1);
    let items: Vec<GgItem> = all.into_iter().skip(page * PAGE).take(PAGE).map(|i| GgItem { saved: saved.contains(&i.id), ..i.clone() }).collect();
    let mut counts: std::collections::BTreeMap<u32, usize> = Default::default();
    for i in filter(&cat.items, &query, None, animated, adult, "popular") { *counts.entry(i.category).or_default() += 1; }
    let categories = counts.into_iter().map(|(id, count)| GgCategory { id, name: category_name(id), count }).collect();
    if page == 0 { clear_old_previews(&st); }
    Ok(GgSearch { items, total, page, pages, categories, fetched_at: cat.at, site: base() })
}

fn clear_old_previews(st: &Shared) {
    static DONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if DONE.swap(true, std::sync::atomic::Ordering::Relaxed) { return; }
    if let Ok(rd) = std::fs::read_dir(cache_dir(st).join("emojigg")) {
        for f in rd.flatten() { if !age_ok(&f.path(), Duration::from_secs(PREVIEW_DAYS * 24 * 3600)) { let _ = std::fs::remove_file(f.path()); } }
    }
}

async fn download(st: &Shared, url: &str, max: usize) -> R<Vec<u8>> {
    if !image_url_ok(url, &base()) { return Err("That picture isn't from emoji.gg.".into()); }
    let mut resp = st.http.get(url).header("User-Agent", "DesktopCollegeDorms").timeout(Duration::from_secs(30)).send().await
        .map_err(|x| if x.is_timeout() { "emoji.gg took too long to answer.".to_string() } else { format!("I couldn't reach emoji.gg: {}", x.without_url()) })?;
    if !resp.status().is_success() { return Err(format!("emoji.gg said no ({}).", resp.status().as_u16())); }
    if resp.content_length().map_or(false, |n| n as usize > max) { return Err("That picture is too big.".into()); }
    let mut bytes: Vec<u8> = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(|x| format!("The download stopped: {}", x.without_url()))? {
        if bytes.len() + chunk.len() > max { return Err("That picture is too big.".into()); }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

fn find(cat: &Catalog, id: u64) -> R<&GgItem> { cat.items.iter().find(|i| i.id == id).ok_or_else(|| "That picture isn't in emoji.gg's list.".to_string()) }

/// A small copy of a picture for the browser to show, kept on this device for a few days. Returns where it is.
#[tauri::command]
pub async fn emojigg_thumb(state: State<'_, Shared>, id: u64) -> R<String> {
    let st: Shared = state.inner().clone();
    let cat = catalog(&st, false).await?;
    let item = find(&cat, id)?;
    let ext = if item.animated { "gif" } else { "png" };
    let dir = cache_dir(&st).join("emojigg");
    let file = dir.join(format!("{id}.{ext}"));
    // The window may only show files from folders the asset scope lists (the app's own media folder is; this preview cache is not until now).
    let allow = || { let _ = st.app.asset_protocol_scope().allow_directory(&dir, true); };
    if file.is_file() { allow(); return Ok(file.to_string_lossy().into_owned()); }
    let bytes = download(&st, &item.image, MAX_PREVIEW_BYTES).await?;
    if crate::netpic::sniff(&bytes).is_none() { return Err("That isn't a picture.".into()); }
    std::fs::create_dir_all(&dir).map_err(e)?;
    std::fs::write(&file, bytes).map_err(e)?;
    allow();
    Ok(file.to_string_lossy().into_owned())
}

/// Saves a picture from emoji.gg into the library, as an emoji or a sticker, in the folder given. Its name comes from the picture's title (a number is added if
/// that name is taken), and it keeps who made it and where it came from.
#[tauri::command]
pub async fn emojigg_save(state: State<'_, Shared>, id: u64, kind: String, folder_id: Option<String>, room_id: Option<i64>) -> R<EmojiOut> {
    let st: Shared = state.inner().clone();
    let cat = catalog(&st, false).await?;
    let item = find(&cat, id)?.clone();
    let bytes = download(&st, &item.image, MAX_SAVE_BYTES).await?;
    let file_name = item.image.split('?').next().unwrap_or("").rsplit('/').next().unwrap_or("emoji.png").to_string();
    let who = if item.by.is_empty() { String::new() } else { format!(" · by {}", item.by) };
    let n = NewEmoji {
        kind, file_name, name_raw: item.title.clone(), meaning_raw: String::new(), room_id, folder_id,
        tags: vec![category_name(item.category).to_lowercase()], credit: format!("emoji.gg #{id}{who}"), bytes, unique: true,
    };
    add_emoji_core(&st, n).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list() -> Vec<GgItem> {
        parse_list(br#"[
          {"id":1,"title":"Happy Cat","slug":"1_happy_cat","image":"https://cdn3.emoji.gg/emojis/1_happy_cat.png","category":15,"faves":5,"submitted_by":"Ann"},
          {"id":2,"title":"Dancing Frog","slug":"2_dancing_frog","image":"https://cdn3.emoji.gg/emojis/2_dancing_frog.gif","category":8,"faves":50,"submitted_by":"Bob"},
          {"id":3,"title":"Spicy","slug":"3_spicy","image":"https://cdn3.emoji.gg/emojis/3_spicy.png","category":9,"faves":99,"submitted_by":"Cy"},
          {"id":0,"title":"No id","slug":"x","image":"https://cdn3.emoji.gg/emojis/x.png","category":1},
          {"id":4,"title":"No picture","slug":"y","image":"","category":1}
        ]"#).unwrap()
    }

    #[test]
    fn the_list_is_read_and_unusable_entries_are_dropped() {
        let l = list();
        assert_eq!(l.iter().map(|i| i.id).collect::<Vec<_>>(), vec![1, 2, 3]);
        assert!(l[1].animated && !l[0].animated);
        assert_eq!(l[0].by, "Ann");
        assert!(parse_list(b"not json").is_err());
    }

    #[test]
    fn searching_hides_adult_pictures_unless_asked_and_filters_and_orders() {
        let l = list();
        let names = |v: Vec<&GgItem>| v.iter().map(|i| i.title.clone()).collect::<Vec<_>>();
        assert_eq!(names(filter(&l, "", None, None, false, "popular")), vec!["Dancing Frog", "Happy Cat"], "most liked first, adult left out");
        assert_eq!(names(filter(&l, "", None, None, true, "popular")), vec!["Spicy", "Dancing Frog", "Happy Cat"]);
        assert_eq!(names(filter(&l, "CAT", None, None, false, "popular")), vec!["Happy Cat"], "the search ignores case");
        assert_eq!(names(filter(&l, "", Some(8), None, false, "popular")), vec!["Dancing Frog"]);
        assert_eq!(names(filter(&l, "", None, Some(false), false, "popular")), vec!["Happy Cat"], "still pictures only");
        assert_eq!(names(filter(&l, "", None, None, false, "new")), vec!["Dancing Frog", "Happy Cat"]);
        assert_eq!(names(filter(&l, "", None, None, false, "name")), vec!["Dancing Frog", "Happy Cat"]);
        assert_eq!(names(filter(&l, "2_dancing", None, None, false, "popular")), vec!["Dancing Frog"], "the slug is searched too");
    }

    #[test]
    fn only_emoji_gg_pictures_over_https_are_ever_fetched() {
        let b = "https://emoji.gg";
        assert!(image_url_ok("https://cdn3.emoji.gg/emojis/1_x.png", b) && image_url_ok("https://emoji.gg/a.png", b));
        for bad in ["http://cdn3.emoji.gg/a.png", "https://evil.example/a.png", "https://emoji.gg.evil.example/a.png", "https://user:pw@cdn3.emoji.gg/a.png", "file:///etc/passwd", "ftp://emoji.gg/a.png", "not a url", "https://notemoji.gg/a.png"] {
            assert!(!image_url_ok(bad, b), "{bad}");
        }
        assert!(image_url_ok("http://127.0.0.1:18997/a.png", "http://127.0.0.1:18997") && !image_url_ok("http://127.0.0.1:1/a.png", "http://127.0.0.1:18997"), "a stand-in for tests only allows itself");
        assert_eq!(category_name(4), "Anime");
        assert_eq!(category_name(99), "Category 99");
    }
}
