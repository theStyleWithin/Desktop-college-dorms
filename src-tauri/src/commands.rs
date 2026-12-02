use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use dorms_core::prompt::{build_prompt, clean_reply, join_continuation, substitute, HistoryItem, PromptInput, PromptSettings};
use dorms_core::{CardError, CardSpec};
use serde::Serialize;
use serde_json::json;
use tauri::ipc::{InvokeBody, Request, Response};
use tauri::{Emitter, Manager, State};
use tokio::sync::Notify;

use crate::db::{self, ApiProfile, Character, Chat, Media, Message, Settings};
use crate::llm::{self, Auth, Endpoint, Extras, GenParams};
use crate::{llama, secrets, AppState, Shared};

type R<T> = Result<T, String>;

/// Largest card file we will parse (cards are normally well under 5 MB).
const MAX_CARD_BYTES: usize = 64 * 1024 * 1024;
/// How many MB a gallery takes of a file of this kind (`image`, `gif` or `video`): pictures and GIFs 60, videos `MAX_GALLERY_VIDEO_MB`.
pub(crate) fn gallery_limit_mb(kind: &str) -> usize { if kind == "video" { MAX_GALLERY_VIDEO_MB } else { 60 } }
/// The biggest video a character's gallery takes, in MB (pictures and GIFs: 60 MB).
pub(crate) const MAX_GALLERY_VIDEO_MB: usize = 500;

pub(crate) fn e<E: std::fmt::Display>(err: E) -> String {
    err.to_string()
}

/// Whose data this session may touch. `None` is the guest space. Chosen by signing in, never by the web view.
pub(crate) fn owner(st: &AppState) -> R<db::Owner> {
    let s = st.session.lock().unwrap();
    if s.chosen { Ok(s.profile.clone()) } else { Err("Pick a profile first.".into()) }
}

/// Secrets (API keys) are kept per profile so people sharing a computer never share keys.
fn skey(o: &db::Owner, name: &str) -> String {
    match o {
        None => name.to_string(),
        Some(id) => format!("{name}@{id}"),
    }
}

pub(crate) fn uid() -> String {
    uuid::Uuid::new_v4().to_string()
}

pub(crate) fn emit(st: &AppState, event: &str, payload: serde_json::Value) {
    let _ = st.app.emit(event, payload);
}

// ---------------------------------------------------------------------------
// App info
// ---------------------------------------------------------------------------

#[derive(Serialize)]
pub struct AppInfo {
    version: &'static str,
    data_dir: String,
    portable: bool,
    platform: &'static str,
    local_engine: bool,
}

#[tauri::command]
pub fn app_info(state: State<'_, Shared>) -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION"),
        data_dir: state.data_dir.to_string_lossy().to_string(),
        portable: cfg!(feature = "portable"),
        platform: std::env::consts::OS,
        local_engine: llama::engine_supported(),
    }
}

// ---------------------------------------------------------------------------
// Characters
// ---------------------------------------------------------------------------

#[derive(Serialize)]
pub struct OutfitOut {
    id: String,
    name: String,
    path: String,
}

#[derive(Serialize)]
pub struct CharacterOut {
    #[serde(flatten)]
    pub(crate) c: Character,
    /// What to show right now: the outfit being worn, or the original model.
    media_path: Option<String>,
    /// The wardrobe: where each extra outfit's model file is.
    outfit_paths: Vec<OutfitOut>,
    /// Where each gallery picture is (by its id).
    gallery_paths: Vec<GalleryPath>,
}

#[derive(Serialize)]
pub struct GalleryPath {
    pub id: String,
    pub path: String,
    /// True for a linked file that isn't where it was (moved or deleted).
    #[serde(default)]
    pub missing: bool,
}

fn out(st: &AppState, c: Character) -> CharacterOut {
    let abs = |f: &str| st.data_dir.join(f).to_string_lossy().to_string();
    let worn = c.outfit.as_ref().and_then(|id| c.outfits.iter().find(|o| &o.id == id));
    let media_path = worn.map(|o| abs(&o.file)).or_else(|| c.media.as_ref().map(|m| abs(&m.file)));
    let outfit_paths = c.outfits.iter().map(|o| OutfitOut { id: o.id.clone(), name: o.name.clone(), path: abs(&o.file) }).collect();
    let scope = st.app.asset_protocol_scope();
    let gallery_paths = c.gallery.iter().map(|g| {
        // a linked file is read from where it is (the web view may read just that file)
        if !g.link.is_empty() { let _ = scope.allow_file(&g.link); return GalleryPath { id: g.id.clone(), path: g.link.clone(), missing: !std::path::Path::new(&g.link).exists() }; }
        GalleryPath { id: g.id.clone(), path: abs(&g.file), missing: false }
    }).collect();
    CharacterOut { c, media_path, outfit_paths, gallery_paths }
}

pub(crate) fn raw_body<'a>(req: &'a Request<'_>) -> R<&'a [u8]> {
    match req.body() {
        InvokeBody::Raw(b) => Ok(b.as_slice()),
        _ => Err("Expected a binary payload".into()),
    }
}

pub(crate) fn header(req: &Request<'_>, name: &str) -> String {
    let raw = req.headers().get(name).and_then(|v| v.to_str().ok()).unwrap_or("");
    // header values are percent-encoded by the frontend (file names may be non-ASCII)
    let b = raw.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Some(h) = raw.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(h);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub(crate) fn media_kind(file_name: &str) -> R<(&'static str, String)> {
    let ext = std::path::Path::new(file_name)
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or("")
        .to_lowercase();
    let kind = match ext.as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "avif" | "bmp" => "image",
        "gif" => "gif",
        "mp4" | "webm" | "mov" | "m4v" | "ogv" => "video",
        "vrm" => "vrm",
        _ => return Err("Unsupported file type. Use JPG, PNG, WebP, GIF, MP4/WebM video, or a VRM model.".into()),
    };
    Ok((kind, ext))
}

fn write_media(st: &AppState, char_id: &str, file_name: &str, bytes: &[u8]) -> R<Media> {
    let (kind, ext) = media_kind(file_name)?;
    let rel = format!("media/{char_id}-{}.{ext}", db::now());
    std::fs::write(st.data_dir.join(&rel), bytes).map_err(e)?;
    Ok(Media { kind: kind.into(), file: rel })
}

fn remove_media_file(st: &AppState, m: &Option<Media>) {
    if let Some(m) = m {
        let _ = std::fs::remove_file(st.data_dir.join(&m.file));
    }
}

#[tauri::command]
pub fn list_characters(state: State<'_, Shared>) -> R<Vec<CharacterOut>> {
    let o = owner(&state)?;
    crate::starters::ensure(&state.db.lock().unwrap(), &state.data_dir, &o);
    let list = db::list_characters(&state.db.lock().unwrap(), &o).map_err(e)?;
    Ok(list.into_iter().map(|c| out(&state, c)).collect())
}

#[tauri::command]
pub fn get_character(state: State<'_, Shared>, id: String) -> R<Option<CharacterOut>> {
    let c = db::get_character(&state.db.lock().unwrap(), &id, &owner(&state)?).map_err(e)?;
    Ok(c.map(|c| out(&state, c)))
}

#[tauri::command]
pub fn save_character(state: State<'_, Shared>, mut character: Character) -> R<CharacterOut> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    let now = db::now();
    // an id that isn't one of this profile's characters is treated as a new character
    let known = !character.id.is_empty() && db::get_character(&db, &character.id, &o).map_err(e)?.is_some();
    if !known {
        character.id = uid();
        character.created_at = now;
        character.folder = None;
    }
    // media is owned by the backend; never trust the frontend copy
    if let Some(existing) = db::get_character(&db, &character.id, &o).map_err(e)? {
        character.media = existing.media;
        character.outfits = existing.outfits;
        character.outfit = existing.outfit;
        character.gallery = existing.gallery; // the gallery too: it only changes through its own commands
        character.gallery_mode = existing.gallery_mode;
        character.folder = existing.folder; // filing is done by dragging, not by editing
        if character.created_at == 0 {
            character.created_at = existing.created_at;
        }
    }
    character.frame = character.frame.and_then(|f| f.clean());
    // only this person's own lorebooks can be attached (each once)
    let mine: Vec<String> = db::list_lorebooks(&db, &o).map_err(e)?.into_iter().map(|b| b.id).collect();
    let mut seen = std::collections::HashSet::new();
    character.lorebooks.retain(|l| mine.contains(l) && seen.insert(l.clone()));
    // the playbook it comes with has to be one of this person's own
    if !character.playbook.is_empty() && crate::playbook::get(&db, &character.playbook, &o).is_none() {
        character.playbook.clear();
    }
    character.updated_at = now;
    db::save_character(&db, &character, &o).map_err(e)?;
    Ok(out(&state, character))
}

/// Move/zoom the avatar picture (kept apart from the card text so adjusting it never touches unsaved edits).
#[tauri::command]
pub fn set_frame(state: State<'_, Shared>, id: String, frame: Option<db::Frame>) -> R<CharacterOut> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    let mut c = db::get_character(&db, &id, &o).map_err(e)?.ok_or("Character not found")?;
    c.frame = frame.and_then(|f| f.clean());
    c.updated_at = db::now();
    db::save_character(&db, &c, &o).map_err(e)?;
    Ok(out(&state, c))
}

#[tauri::command]
pub fn delete_character(state: State<'_, Shared>, id: String) -> R<()> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    if let Some(c) = db::get_character(&db, &id, &o).map_err(e)? {
        remove_media_file(&state, &c.media);
        for f in &c.outfits {
            let _ = std::fs::remove_file(state.data_dir.join(&f.file));
        }
        for g in c.gallery.iter().filter(|g| g.link.is_empty()) {
            let _ = std::fs::remove_file(state.data_dir.join(&g.file));
        }
    }
    db::delete_character(&db, &id, &o).map_err(e)
}

#[derive(Serialize)]
pub struct Usage {
    character_id: String,
    messages: i64,
}

/// How many messages each character has written (most first): the "most used characters" list.
#[tauri::command]
pub fn character_usage(state: State<'_, Shared>) -> R<Vec<Usage>> {
    let o = owner(&state)?;
    let l = db::character_usage(&state.db.lock().unwrap(), &o).map_err(e)?;
    Ok(l.into_iter().map(|(character_id, messages)| Usage { character_id, messages }).collect())
}

#[tauri::command]
pub fn set_favorite(state: State<'_, Shared>, id: String, favorite: bool) -> R<()> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    if let Some(mut c) = db::get_character(&db, &id, &o).map_err(e)? {
        c.favorite = favorite;
        db::save_character(&db, &c, &o).map_err(e)?;
    }
    Ok(())
}

/// Body: raw file bytes. Headers: `x-char-id`, `x-file-name` (percent-encoded).
#[tauri::command]
pub fn set_media(request: Request<'_>, state: State<'_, Shared>) -> R<CharacterOut> {
    let id = header(&request, "x-char-id");
    let name = header(&request, "x-file-name");
    let bytes = raw_body(&request)?;
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    let mut c = db::get_character(&db, &id, &o).map_err(e)?.ok_or("Save the character first")?;
    let media = write_media(&state, &id, &name, bytes)?;
    remove_media_file(&state, &c.media);
    c.media = Some(media);
    c.updated_at = db::now();
    db::save_character(&db, &c, &o).map_err(e)?;
    Ok(out(&state, c))
}

// ---- wardrobe: extra outfits (VRM models) for a 3D character ---------------------------------------------

const MAX_OUTFITS: usize = 24;

fn clean_outfit_name(n: &str) -> String {
    let n: String = n.chars().filter(|c| !c.is_control()).collect();
    let n = n.trim();
    if n.is_empty() { "Outfit".to_string() } else { n.chars().take(40).collect() }
}

/// Adds an outfit: another VRM of the same character (exported from VRoid Studio or similar) and puts it on.
/// Body: raw file bytes. Headers: `x-char-id`, `x-file-name` (percent-encoded), optional `x-outfit-name`.
#[tauri::command]
pub fn add_outfit(request: Request<'_>, state: State<'_, Shared>) -> R<CharacterOut> {
    let id = header(&request, "x-char-id");
    let file_name = header(&request, "x-file-name");
    let wanted = header(&request, "x-outfit-name");
    let bytes = raw_body(&request)?;
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    let mut c = db::get_character(&db, &id, &o).map_err(e)?.ok_or("Save the character first")?;
    if c.media.as_ref().map(|m| m.kind.as_str()) != Some("vrm") {
        return Err("Outfits are for 3D characters. Give this character a VRM model first.".into());
    }
    if c.outfits.len() >= MAX_OUTFITS {
        return Err(format!("That's the most outfits one character can have ({MAX_OUTFITS}). Remove one first."));
    }
    let (kind, _) = media_kind(&file_name)?;
    if kind != "vrm" {
        return Err("An outfit has to be a VRM model (.vrm), for example the same character exported with different clothes.".into());
    }
    let media = write_media(&state, &format!("{id}-outfit"), &file_name, bytes)?;
    let stem = std::path::Path::new(&file_name).file_stem().and_then(|s| s.to_str()).unwrap_or("Outfit");
    let mut name = clean_outfit_name(if wanted.trim().is_empty() { stem } else { &wanted });
    let base = name.clone();
    let mut n = 2;
    while c.outfits.iter().any(|x| x.name.eq_ignore_ascii_case(&name)) {
        name = format!("{base} {n}");
        n += 1;
    }
    let outfit = db::Outfit { id: uid(), name, file: media.file };
    c.outfit = Some(outfit.id.clone());
    c.outfits.push(outfit);
    c.updated_at = db::now();
    db::save_character(&db, &c, &o).map_err(e)?;
    Ok(out(&state, c))
}

/// Puts an outfit on (`None` = back to the original model).
#[tauri::command]
pub fn set_outfit(state: State<'_, Shared>, id: String, outfit_id: Option<String>) -> R<CharacterOut> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    let mut c = db::get_character(&db, &id, &o).map_err(e)?.ok_or("Character not found")?;
    match outfit_id.filter(|x| !x.is_empty()) {
        Some(oid) => {
            if !c.outfits.iter().any(|x| x.id == oid) { return Err("That outfit isn't in the wardrobe any more.".into()); }
            c.outfit = Some(oid);
        }
        None => c.outfit = None,
    }
    db::save_character(&db, &c, &o).map_err(e)?;
    Ok(out(&state, c))
}

#[tauri::command]
pub fn rename_outfit(state: State<'_, Shared>, id: String, outfit_id: String, name: String) -> R<CharacterOut> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    let mut c = db::get_character(&db, &id, &o).map_err(e)?.ok_or("Character not found")?;
    let name = clean_outfit_name(&name);
    if c.outfits.iter().any(|x| x.id != outfit_id && x.name.eq_ignore_ascii_case(&name)) {
        return Err(format!("There's already an outfit called \"{name}\"."));
    }
    c.outfits.iter_mut().find(|x| x.id == outfit_id).ok_or("That outfit isn't in the wardrobe any more.")?.name = name;
    db::save_character(&db, &c, &o).map_err(e)?;
    Ok(out(&state, c))
}

#[tauri::command]
pub fn remove_outfit(state: State<'_, Shared>, id: String, outfit_id: String) -> R<CharacterOut> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    let mut c = db::get_character(&db, &id, &o).map_err(e)?.ok_or("Character not found")?;
    if let Some(i) = c.outfits.iter().position(|x| x.id == outfit_id) {
        let gone = c.outfits.remove(i);
        let _ = std::fs::remove_file(state.data_dir.join(&gone.file));
        if c.outfit.as_deref() == Some(&outfit_id) { c.outfit = None; }
        db::save_character(&db, &c, &o).map_err(e)?;
    }
    Ok(out(&state, c))
}

// ---- gallery: more pictures of a character, shown by mood or at random --------------------------------------

const MAX_GALLERY: usize = 200;

/// Adds a picture, GIF or short video to the character's gallery.
/// Body: raw file bytes. Headers: `x-char-id`, `x-file-name` (percent-encoded).
#[tauri::command]
pub fn add_gallery_image(request: Request<'_>, state: State<'_, Shared>) -> R<CharacterOut> {
    let id = header(&request, "x-char-id");
    let file_name = header(&request, "x-file-name");
    let bytes = raw_body(&request)?;
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    let mut c = db::get_character(&db, &id, &o).map_err(e)?.ok_or("Save the character first")?;
    if c.gallery.len() >= MAX_GALLERY {
        return Err(format!("That's the most pictures one gallery can hold ({MAX_GALLERY}). Remove some first."));
    }
    let (kind, ext) = media_kind(&file_name)?;
    if kind == "vrm" {
        return Err("A gallery holds pictures, GIFs and videos. (A 3D model is the character's main model.)".into());
    }
    // pictures stay modest, but a video (a 4K clip is easily a few hundred MB) can be much bigger
    let (max_mb, what) = (gallery_limit_mb(kind), if kind == "video" { "video" } else { "picture" });
    if bytes.len() > max_mb * 1024 * 1024 {
        return Err(format!("That file is too large for a gallery {what} ({max_mb} MB at most)."));
    }
    let item_id = uid();
    let rel = format!("media/{id}-gal-{item_id}.{ext}");
    std::fs::write(state.data_dir.join(&rel), bytes).map_err(e)?;
    c.gallery.push(db::GalleryItem { id: item_id, file: rel, kind: kind.into(), moods: vec![], link: String::new() });
    c.updated_at = db::now();
    db::save_character(&db, &c, &o).map_err(e)?;
    Ok(out(&state, c))
}

/// Checks a file the person chose to link (a real picture, GIF or video outside the app's own data folder). Returns its real place and what kind it is.
fn linkable(state: &AppState, path: &str) -> R<(std::path::PathBuf, String, &'static str)> {
    if cfg!(target_os = "android") { return Err("A phone can't link to files in place; add the file itself.".into()); }
    let real = std::path::Path::new(path).canonicalize().map_err(|_| "I couldn't find that file.".to_string())?;
    if !real.is_file() { return Err("That isn't a file.".into()); }
    let real_s = { let t = real.to_string_lossy().into_owned(); t.strip_prefix(r"\\?\").map(str::to_string).unwrap_or(t) };
    let name = real.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let (kind, _ext) = media_kind(&name)?;
    if kind == "vrm" { return Err("A gallery holds pictures, GIFs and videos. (A 3D model is the character's main model.)".into()); }
    if state.data_dir.canonicalize().map(|d| real.starts_with(d)).unwrap_or(false) || real.starts_with(&state.data_dir) { return Err("That file is inside the app's own data folder; add it as a file instead.".into()); }
    Ok((real, real_s, kind))
}

/// Adds a picture, GIF or video to the character's gallery by remembering where the file is on this computer, instead of making a copy (for a big video).
/// The file is never changed, moved or deleted; if it is moved or deleted later, the gallery just can't show it. Desktop only.
#[tauri::command]
pub fn link_gallery_file(state: State<'_, Shared>, id: String, path: String) -> R<CharacterOut> {
    let (real, real_s, kind) = linkable(&state, &path)?;
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    let mut c = db::get_character(&db, &id, &o).map_err(e)?.ok_or("Save the character first")?;
    if c.gallery.len() >= MAX_GALLERY { return Err(format!("That's the most pictures one gallery can hold ({MAX_GALLERY}). Remove some first.")); }
    if c.gallery.iter().any(|g| g.link == real_s) { return Err("That file is already in this gallery.".into()); }
    let _ = state.app.asset_protocol_scope().allow_file(&real);
    c.gallery.push(db::GalleryItem { id: uid(), file: String::new(), kind: kind.into(), moods: vec![], link: real_s });
    c.updated_at = db::now();
    db::save_character(&db, &c, &o).map_err(e)?;
    Ok(out(&state, c))
}

#[derive(Serialize)]
pub struct RelocOut {
    pub character: CharacterOut,
    /// How many other linked files were found in the same new place and pointed there too.
    pub also: usize,
}

/// Points a linked gallery file at its new place (the person moved it). Any other linked file that was in the same old folder and is missing now, but is in the
/// new folder under the same name, is pointed there too (so moving a whole folder of videos is one choice, not many).
#[tauri::command]
pub fn relocate_gallery_link(state: State<'_, Shared>, id: String, item_id: String, path: String) -> R<RelocOut> {
    let (real, real_s, kind) = linkable(&state, &path)?;
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    let mut c = db::get_character(&db, &id, &o).map_err(e)?.ok_or("That character isn't here any more.")?;
    if c.gallery.iter().any(|g| g.id != item_id && g.link == real_s) { return Err("That file is already in this gallery.".into()); }
    let item = c.gallery.iter_mut().find(|g| g.id == item_id).ok_or("That picture isn't in the gallery any more.")?;
    if item.link.is_empty() { return Err("That picture is kept by the app, not linked to a file.".into()); }
    let old = std::path::PathBuf::from(&item.link);
    item.link = real_s; item.kind = kind.into();
    let _ = state.app.asset_protocol_scope().allow_file(&real);
    c.updated_at = db::now();
    db::save_character(&db, &c, &o).map_err(e)?;
    // the others that were in the same folder and are missing now
    let (old_dir, new_dir) = (old.parent().map(|p| p.to_path_buf()), real.parent().map(|p| p.to_path_buf()));
    let mut also = 0;
    if let (Some(od), Some(nd)) = (old_dir, new_dir) {
        for mut other in db::list_characters(&db, &o).map_err(e)? {
            let mut changed = false;
            for g in other.gallery.iter_mut().filter(|g| !g.link.is_empty()) {
                let gp = std::path::Path::new(&g.link);
                if gp.exists() || gp.parent() != Some(od.as_path()) { continue; }
                let Some(name) = gp.file_name() else { continue };
                let cand = nd.join(name);
                if let Ok(real2) = cand.canonicalize().and_then(|p| if p.is_file() { Ok(p) } else { Err(std::io::ErrorKind::NotFound.into()) }) {
                    if linkable(&state, &real2.to_string_lossy()).is_ok() {
                        let s2 = { let t = real2.to_string_lossy().into_owned(); t.strip_prefix(r"\\?\").map(str::to_string).unwrap_or(t) };
                        let _ = state.app.asset_protocol_scope().allow_file(&real2);
                        g.link = s2; changed = true; also += 1;
                    }
                }
            }
            if changed { other.updated_at = db::now(); db::save_character(&db, &other, &o).map_err(e)?; }
        }
    }
    let c = db::get_character(&db, &id, &o).map_err(e)?.ok_or("That character isn't here any more.")?;
    Ok(RelocOut { character: out(&state, c), also })
}

/// Which moods a gallery picture shows (unknown ones are ignored).
#[tauri::command]
pub fn set_gallery_moods(state: State<'_, Shared>, id: String, item_id: String, moods: Vec<String>) -> R<CharacterOut> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    let mut c = db::get_character(&db, &id, &o).map_err(e)?.ok_or("Character not found")?;
    let item = c.gallery.iter_mut().find(|g| g.id == item_id).ok_or("That picture isn't in the gallery any more.")?;
    let mut clean: Vec<String> = vec![];
    for m in moods {
        if db::GALLERY_MOODS.contains(&m.as_str()) && !clean.contains(&m) {
            clean.push(m);
        }
    }
    item.moods = clean;
    c.updated_at = db::now();
    db::save_character(&db, &c, &o).map_err(e)?;
    Ok(out(&state, c))
}

#[tauri::command]
pub fn remove_gallery_item(state: State<'_, Shared>, id: String, item_id: String) -> R<CharacterOut> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    let mut c = db::get_character(&db, &id, &o).map_err(e)?.ok_or("Character not found")?;
    if let Some(i) = c.gallery.iter().position(|g| g.id == item_id) {
        let gone = c.gallery.remove(i);
        let _ = db::delete_gallery_comments_under(&db, &o, &format!("char:{id}:{}", gone.id));
        if gone.link.is_empty() { let _ = std::fs::remove_file(state.data_dir.join(&gone.file)); }   // a linked file is the person's own: never deleted
        c.updated_at = db::now();
        db::save_character(&db, &c, &o).map_err(e)?;
    }
    Ok(out(&state, c))
}

/// `fixed` (the main picture), `random` (a new one after each reply) or `mood` (the one that fits the reply's mood).
#[tauri::command]
pub fn set_gallery_mode(state: State<'_, Shared>, id: String, mode: String) -> R<CharacterOut> {
    if !["fixed", "random", "mood"].contains(&mode.as_str()) {
        return Err("Unknown gallery mode.".into());
    }
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    let mut c = db::get_character(&db, &id, &o).map_err(e)?.ok_or("Character not found")?;
    c.gallery_mode = mode;
    c.updated_at = db::now();
    db::save_character(&db, &c, &o).map_err(e)?;
    Ok(out(&state, c))
}

#[tauri::command]
pub fn clear_media(state: State<'_, Shared>, id: String) -> R<CharacterOut> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    let mut c = db::get_character(&db, &id, &o).map_err(e)?.ok_or("Character not found")?;
    remove_media_file(&state, &c.media);
    c.media = None;
    c.updated_at = db::now();
    db::save_character(&db, &c, &o).map_err(e)?;
    Ok(out(&state, c))
}

#[derive(Serialize)]
pub struct ImportOut {
    pub(crate) character: CharacterOut,
    warnings: Vec<String>,
    spec: String,
}

/// Import a character card (.json or .png). Body: file bytes; header `x-file-name`.
/// Error `NO_CARD` means a PNG without card data (the UI offers it as an avatar).
#[tauri::command]
pub fn import_card(request: Request<'_>, state: State<'_, Shared>) -> R<ImportOut> {
    let bytes = raw_body(&request)?;
    let name = header(&request, "x-file-name");
    import_bytes(&state, bytes, &name)
}

/// The body of `import_card`, also used for cards handed over on the command line (see `handoff`).
pub(crate) fn import_bytes(state: &AppState, bytes: &[u8], name: &str) -> R<ImportOut> {
    let is_png = dorms_core::png::is_png(bytes);
    if bytes.len() > MAX_CARD_BYTES {
        return Err(format!("That file is too large to be a character card (over {} MB).", MAX_CARD_BYTES / 1_048_576));
    }
    let parsed = if is_png { dorms_core::import_png(bytes) } else { dorms_core::import_json(bytes) }
        .map_err(|err| match err {
            CardError::NoCardInPng => "NO_CARD".to_string(),
            other => other.to_string(),
        })?;

    let spec = format!("{:?}", parsed.spec);
    let now = db::now();
    let mut ch = Character {
        id: uid(),
        card: parsed.data,
        media: None,
        outfits: vec![],
        gallery: vec![],
        gallery_mode: String::new(),
        outfit: None,
        frame: None,
        folder: None,
        order: None,
        lorebooks: vec![],
        playbook: String::new(),
        favorite: false,
        created_at: now,
        updated_at: now,
        last_used: 0,
        trusted: true,
    };
    // Downloaded cards may carry prompt-injection style instructions. Their own system prompt
    // and post-history instructions are used only as lower-priority notes until the user trusts the card.
    let mut warnings = parsed.warnings;
    if !ch.card.system_prompt.trim().is_empty() || !ch.card.post_history_instructions.trim().is_empty() {
        ch.trusted = false;
        warnings.push("This card has its own system prompt or post-history instructions. They are used only as lower-priority notes until you choose to trust the card (Edit → Advanced).".into());
    }
    if ch.card.name.trim().is_empty() {
        let stem = std::path::Path::new(name).file_stem().and_then(|s| s.to_str()).unwrap_or("Imported character");
        ch.card.name = stem.to_string();
    }
    if is_png {
        ch.media = write_media(state, &ch.id, "card.png", bytes).ok();
    }
    db::save_character(&state.db.lock().unwrap(), &ch, &owner(state)?).map_err(e)?;
    Ok(ImportOut { character: out(state, ch), warnings, spec })
}

/// format: `png` | `json_v2` | `json_v3`
#[tauri::command]
pub fn export_card(state: State<'_, Shared>, id: String, format: String) -> R<Response> {
    let c = db::get_character(&state.db.lock().unwrap(), &id, &owner(&state)?).map_err(e)?.ok_or("Character not found")?;
    let bytes = match format.as_str() {
        "png" => {
            let base = c
                .media
                .as_ref()
                .filter(|m| m.kind == "image" || m.kind == "gif")
                .and_then(|m| std::fs::read(state.data_dir.join(&m.file)).ok());
            dorms_core::export_png(&c.card, base.as_deref()).map_err(e)?
        }
        "json_v3" => dorms_core::export_json(&c.card, CardSpec::V3),
        _ => dorms_core::export_json(&c.card, CardSpec::V2),
    };
    Ok(Response::new(bytes))
}

// ---------------------------------------------------------------------------
// Dorms, chats, messages
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn list_dorms(state: State<'_, Shared>) -> R<Vec<crate::extras::DormOut>> {
    let l = db::list_dorms(&state.db.lock().unwrap(), &owner(&state)?).map_err(e)?;
    Ok(l.into_iter().map(|d| crate::extras::dorm_out(&state, d)).collect())
}

#[tauri::command]
pub fn create_dorm(state: State<'_, Shared>, name: String, room_id: Option<i64>) -> R<crate::extras::DormOut> {
    let d = db::create_dorm(&state.db.lock().unwrap(), name.trim(), room_id, &owner(&state)?).map_err(e)?;
    Ok(crate::extras::dorm_out(&state, d))
}

#[tauri::command]
pub fn rename_dorm(state: State<'_, Shared>, id: i64, name: String) -> R<()> {
    db::rename_dorm(&state.db.lock().unwrap(), id, name.trim(), &owner(&state)?).map_err(e)
}

#[tauri::command]
pub fn delete_dorm(state: State<'_, Shared>, id: i64) -> R<()> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    if let Some(d) = db::get_dorm(&db, id, &o).map_err(e)? {
        if !d.music.is_empty() {
            let _ = std::fs::remove_file(state.data_dir.join(&d.music));
        }
    }
    db::delete_dorm(&db, id, &o).map_err(e)
}

#[tauri::command]
pub fn list_chats(state: State<'_, Shared>) -> R<Vec<Chat>> {
    db::list_chats(&state.db.lock().unwrap(), &owner(&state)?).map_err(e)
}

#[tauri::command]
pub fn create_chat(
    state: State<'_, Shared>,
    dorm_id: Option<i64>,
    name: String,
    kind: String,
    character_ids: Vec<String>,
    opening: Option<usize>,
) -> R<Chat> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    let kind = if ["dm", "group", "channel"].contains(&kind.as_str()) { kind } else { "dm".into() };
    let chat = db::create_chat(&db, dorm_id, name.trim(), &kind, &character_ids, &o).map_err(e)?;
    // Seed greetings: DMs get the character's, groups get each one's. Channels start empty.
    if kind != "channel" {
        let user = {
            let mut s = db::get_settings(&db, &o);
            crate::extras::apply_persona(&db, &o, &mut s);
            s.user_name
        };
        for id in character_ids.iter().take(if kind == "dm" { 1 } else { usize::MAX }) {
            if let Some(c) = db::get_character(&db, id, &o).map_err(e)? {
                let mut greetings: Vec<String> = vec![];
                if !c.card.first_mes.trim().is_empty() {
                    greetings.push(c.card.first_mes.clone());
                }
                greetings.extend(c.card.alternate_greetings.iter().filter(|g| !g.trim().is_empty()).cloned());
                if kind != "dm" {
                    greetings.truncate(1);
                }
                if greetings.is_empty() {
                    continue;
                }
                let swipes: Vec<String> = greetings.iter().map(|g| substitute(g, &c.card.name, &user, "")).collect();
                let msg = db::add_message(&db, chat.id, "character", Some(id), &swipes).map_err(e)?;
                // a one-on-one chat can open with any of the greetings (the others stay one swipe away)
                if let (Some(k), "dm") = (opening, kind.as_str()) {
                    if k > 0 && k < swipes.len() {
                        db::save_message_swipes(&db, msg.id, &swipes, k as i64).map_err(e)?;
                    }
                }
            }
        }
    }
    Ok(chat)
}

#[tauri::command]
pub fn update_chat(state: State<'_, Shared>, chat: Chat) -> R<()> {
    db::update_chat(&state.db.lock().unwrap(), &chat, &owner(&state)?).map_err(e)
}

#[tauri::command]
pub fn delete_chat(state: State<'_, Shared>, id: i64) -> R<()> {
    let o = owner(&state)?;
    stop_auto(&state, id);
    db::delete_chat(&state.db.lock().unwrap(), id, &o).map_err(e)
}

#[tauri::command]
pub fn list_messages(state: State<'_, Shared>, chat_id: i64) -> R<Vec<Message>> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    db::get_chat(&db, chat_id, &o).map_err(e)?.ok_or("Chat not found")?;
    db::list_messages(&db, chat_id).map_err(e)
}

#[tauri::command]
pub fn add_user_message(state: State<'_, Shared>, chat_id: i64, text: String) -> R<Message> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    db::get_chat(&db, chat_id, &o).map_err(e)?.ok_or("Chat not found")?;
    let m = db::add_message(&db, chat_id, "user", None, &[text.clone()]).map_err(e)?;
    crate::extras::on_user_message(&state, &db, chat_id, &o, &text);
    Ok(m)
}

#[tauri::command]
pub fn edit_message(state: State<'_, Shared>, id: i64, text: String) -> R<Message> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    if !db::message_owned(&db, id, &o).map_err(e)? {
        return Err("Message not found".into());
    }
    let mut m = db::get_message(&db, id).map_err(e)?.ok_or("Message not found")?;
    let idx = (m.swipe_index.max(0) as usize).min(m.swipes.len().saturating_sub(1));
    if m.swipes.is_empty() {
        m.swipes.push(text);
    } else {
        m.swipes[idx] = text;
    }
    db::save_message_swipes(&db, id, &m.swipes, idx as i64).map_err(e)?;
    Ok(db::get_message(&db, id).map_err(e)?.ok_or("Message not found")?)
}

#[tauri::command]
pub fn delete_message(state: State<'_, Shared>, id: i64) -> R<()> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    if !db::message_owned(&db, id, &o).map_err(e)? {
        return Err("Message not found".into());
    }
    let chat_id = db::get_message(&db, id).map_err(e)?.map(|m| m.chat_id);
    db::delete_message(&db, id).map_err(e)?;
    // the story's state goes back to what the newest remaining reply left
    if let Some(c) = chat_id { crate::playbook::rewind(&db, c); }
    Ok(())
}

#[tauri::command]
pub fn set_swipe(state: State<'_, Shared>, id: i64, index: i64) -> R<Message> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    if !db::message_owned(&db, id, &o).map_err(e)? {
        return Err("Message not found".into());
    }
    let m = db::get_message(&db, id).map_err(e)?.ok_or("Message not found")?;
    let idx = index.clamp(0, m.swipes.len().saturating_sub(1) as i64);
    db::save_message_swipes(&db, id, &m.swipes, idx).map_err(e)?;
    Ok(db::get_message(&db, id).map_err(e)?.ok_or("Message not found")?)
}

#[tauri::command]
pub fn clear_chat(state: State<'_, Shared>, chat_id: i64) -> R<()> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    db::get_chat(&db, chat_id, &o).map_err(e)?.ok_or("Chat not found")?;
    db::clear_messages(&db, chat_id).map_err(e)?;
    crate::playbook::rewind(&db, chat_id);
    Ok(())
}

// ---------------------------------------------------------------------------
// Settings & keys
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn get_settings(state: State<'_, Shared>) -> R<Settings> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    db::migrate_default_persona(&db, &o);
    Ok(db::get_settings(&db, &o))
}

#[tauri::command]
pub fn save_settings(state: State<'_, Shared>, mut settings: Settings) -> R<Settings> {
    settings.context_tokens = settings.context_tokens.clamp(512, 131_072);
    settings.max_tokens = settings.max_tokens.clamp(16, 8192);
    settings.temperature = settings.temperature.clamp(0.0, 2.0);
    settings.top_p = settings.top_p.clamp(0.0, 1.0);
    settings.deco = crate::deco::clean_user(settings.deco);
    for p in settings.profiles.iter_mut() {
        p.id = p.id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
        if p.id.is_empty() {
            p.id = uid();
        }
    }
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    // the active persona has to be one of this person's own (otherwise the plain name is used)
    if !settings.active_persona.is_empty() && db::get_persona(&db, &settings.active_persona, &o).map_err(e)?.is_none() {
        settings.active_persona.clear();
    }
    db::save_settings(&db, &settings, &o).map_err(e)?;
    Ok(settings)
}

#[derive(Serialize)]
pub struct KeyStatus {
    present: bool,
}

/// Secret names: the two built-in providers, or `custom-<profile id>`.
fn check_provider(p: &str) -> R<()> {
    let custom_ok = p.strip_prefix("custom-").map(|id| !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')).unwrap_or(false);
    if p == "openai" || p == "anthropic" || p == "stt" || custom_ok { Ok(()) } else { Err("Unknown provider".into()) }
}

#[tauri::command]
pub fn set_api_key(state: State<'_, Shared>, provider: String, key: String) -> R<String> {
    check_provider(&provider)?;
    let o = owner(&state)?;
    if key.trim().is_empty() {
        secrets::delete(&state.data_dir, &skey(&o, &provider));
        return Ok("none".into());
    }
    secrets::set(&state.data_dir, &skey(&o, &provider), key.trim()).map(String::from)
}

#[tauri::command]
pub fn has_api_key(state: State<'_, Shared>, provider: String) -> R<KeyStatus> {
    check_provider(&provider)?;
    let o = owner(&state)?;
    Ok(KeyStatus { present: secrets::get(&state.data_dir, &skey(&o, &provider)).is_some() })
}

// ---------------------------------------------------------------------------
// Voice input (speech to text)
// ---------------------------------------------------------------------------

/// Plain http is fine for this machine or the local network, never for a server on the internet.
fn voice_url_ok(base: &str) -> R<()> {
    let u = reqwest::Url::parse(base.trim()).map_err(|_| "The voice server address isn't a valid URL (it should look like https://api.openai.com/v1).".to_string())?;
    match u.scheme() {
        "https" => Ok(()),
        "http" => {
            let host = u.host_str().unwrap_or("").trim_matches(['[', ']']); // IPv6 hosts come back in brackets
            let private = host == "localhost" || host.ends_with(".local") || host.parse::<std::net::IpAddr>().map(|ip| match ip {
                std::net::IpAddr::V4(v) => v.is_loopback() || v.is_private() || v.is_link_local(),
                std::net::IpAddr::V6(v) => v.is_loopback(),
            }).unwrap_or(false);
            if private { Ok(()) } else { Err("Voice servers on the internet must use https:// so nobody can listen in. (http:// is only allowed for this computer or your local network.)".into()) }
        }
        _ => Err("The voice server address must start with https:// (or http:// for a server on your own network).".into()),
    }
}

/// Sends one WAV recording to `<stt_url>/audio/transcriptions` and returns the text.
async fn stt_request(st: &Shared, o: &db::Owner, s: &Settings, wav: Vec<u8>) -> R<String> {
    if wav.len() < 64 { return Err("The recording was empty.".into()); }
    if wav.len() > 24 * 1024 * 1024 { return Err("That recording is too long (the limit is about 24 MB). Try a shorter message.".into()); }
    voice_url_ok(&s.stt_url)?;
    let url = format!("{}/audio/transcriptions", s.stt_url.trim().trim_end_matches('/'));
    let part = reqwest::multipart::Part::bytes(wav).file_name("voice.wav").mime_str("audio/wav").map_err(e)?;
    let mut form = reqwest::multipart::Form::new().part("file", part).text("model", s.stt_model.trim().to_string()).text("response_format", "json");
    if !s.stt_language.trim().is_empty() { form = form.text("language", s.stt_language.trim().to_string()); }
    let mut req = st.http.post(&url).multipart(form).timeout(Duration::from_secs(90));
    if let Some(key) = secrets::get(&st.data_dir, &skey(o, "stt")) { req = req.bearer_auth(key); }
    let resp = req.send().await.map_err(|err| {
        if err.is_connect() { format!("Couldn't reach the voice server at {}. Is it running?", s.stt_url.trim()) }
        else if err.is_timeout() { "The voice server took too long to answer.".to_string() }
        else { format!("Voice request failed: {}", err.without_url()) }
    })?;
    let status = resp.status();
    let body = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        let detail = serde_json::from_str::<serde_json::Value>(&body).ok()
            .and_then(|v| v.pointer("/error/message").or_else(|| v.get("error")).or_else(|| v.get("detail")).and_then(|m| m.as_str().map(String::from)))
            .unwrap_or_else(|| body.chars().take(160).collect());
        return Err(match status.as_u16() {
            401 | 403 => format!("The voice server didn't accept your API key. {detail}"),
            404 => format!("That server has no speech-to-text endpoint ({url}). Use OpenAI, Groq, or a Whisper server that offers /audio/transcriptions. {detail}"),
            413 => "The recording was too big for the voice server.".to_string(),
            _ => format!("The voice server answered {status}. {detail}"),
        });
    }
    // OpenAI returns {"text": "..."}; some servers answer with plain text
    let text = serde_json::from_str::<serde_json::Value>(&body).ok().and_then(|v| v.get("text").and_then(|t| t.as_str().map(String::from))).unwrap_or(body);
    Ok(text.trim().to_string())
}

/// Transcribes a recording (16-bit WAV bytes as the raw request body) with the user's voice settings.
#[tauri::command]
pub async fn transcribe_audio(request: Request<'_>, state: State<'_, Shared>) -> R<String> {
    let wav = raw_body(&request)?.to_vec();
    let o = owner(&state)?;
    let s = db::get_settings(&state.db.lock().unwrap(), &o);
    stt_request(&state, &o, &s, wav).await
}

/// Checks the voice server and key with a second of silence.
#[tauri::command]
pub async fn test_voice(state: State<'_, Shared>) -> R<String> {
    let o = owner(&state)?;
    let s = db::get_settings(&state.db.lock().unwrap(), &o);
    let n = 16_000usize; // 1 s of 16 kHz mono silence
    let mut wav = Vec::with_capacity(44 + n * 2);
    wav.extend_from_slice(b"RIFF"); wav.extend_from_slice(&((36 + n * 2) as u32).to_le_bytes()); wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes()); wav.extend_from_slice(&1u16.to_le_bytes()); wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&16_000u32.to_le_bytes()); wav.extend_from_slice(&32_000u32.to_le_bytes()); wav.extend_from_slice(&2u16.to_le_bytes()); wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data"); wav.extend_from_slice(&((n * 2) as u32).to_le_bytes()); wav.resize(44 + n * 2, 0);
    stt_request(&state, &o, &s, wav).await?;
    Ok(format!("Connected to {} ({})", s.stt_url.trim(), s.stt_model.trim()))
}

// ---------------------------------------------------------------------------
// Local models
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn hardware_info() -> llama::Hardware {
    llama::hardware()
}

#[tauri::command]
pub fn list_models(state: State<'_, Shared>) -> Vec<llama::ModelFile> {
    llama::list_models(&state.data_dir)
}

#[tauri::command]
pub fn delete_model(state: State<'_, Shared>, file: String) -> R<()> {
    llama::delete_model(&state.data_dir, &file)
}

#[tauri::command]
pub async fn download_model(state: State<'_, Shared>, url: String, file: String) -> R<()> {
    let st: Shared = state.inner().clone();
    let cancel = Arc::new(Notify::new());
    let key = format!("dl:{file}");
    st.cancels.lock().unwrap().insert(key.clone(), cancel.clone());
    let res = llama::download_model(&st, &url, &file, &cancel).await;
    st.cancels.lock().unwrap().remove(&key);
    if let Err(err) = &res {
        emit(&st, "dorms://model-progress", json!({ "file": file, "downloaded": 0, "total": 0, "done": true, "error": err }));
    }
    res
}

#[tauri::command]
pub fn cancel_download(state: State<'_, Shared>, file: String) {
    if let Some(n) = state.cancels.lock().unwrap().get(&format!("dl:{file}")) {
        n.notify_one();
    }
}

#[tauri::command]
pub async fn local_engine_status(state: State<'_, Shared>) -> R<llama::Status> {
    Ok(llama::status(&state).await)
}

#[tauri::command]
pub async fn stop_local_engine(state: State<'_, Shared>) -> R<()> {
    llama::stop(&state).await;
    Ok(())
}

// ---------------------------------------------------------------------------
// Generation
// ---------------------------------------------------------------------------

/// Turn a user-defined API profile (plus its stored key) into an endpoint.
fn profile_endpoint(st: &AppState, o: &db::Owner, p: &ApiProfile) -> R<Endpoint> {
    if p.base_url.trim().is_empty() {
        return Err(format!("\"{}\" has no address yet. Fill in its base URL in Settings.", p.name));
    }
    if p.model.trim().is_empty() {
        return Err(format!("\"{}\" has no model name yet. Enter one in Settings.", p.name));
    }
    let body = if p.extra_body.trim().is_empty() {
        None
    } else {
        match serde_json::from_str::<serde_json::Value>(&p.extra_body) {
            Ok(v) if v.is_object() => Some(v),
            _ => return Err(format!("The extra JSON body for \"{}\" must be a JSON object, like {{\"key\": \"value\"}}.", p.name)),
        }
    };
    let extras = Extras { headers: p.headers.iter().map(|h| (h.name.clone(), h.value.clone())).collect(), body };
    let key = secrets::get(&st.data_dir, &skey(o, &format!("custom-{}", p.id)));
    let base = p.base_url.trim().to_string();
    if p.format == "anthropic" {
        let key = key.ok_or_else(|| format!("Add the API key for \"{}\" in Settings.", p.name))?;
        return Ok(Endpoint::Anthropic { base, key, model: p.model.trim().to_string(), extras });
    }
    let auth = match p.auth.as_str() {
        "x-api-key" => Auth::XApiKey,
        "header" => Auth::Header(p.auth_header.clone()),
        "none" => Auth::None,
        _ => Auth::Bearer,
    };
    let path = if p.chat_path.trim().is_empty() { "/chat/completions".to_string() } else { p.chat_path.trim().to_string() };
    Ok(Endpoint::OpenAi { base, path, key, auth, model: p.model.trim().to_string(), extras })
}

/// The endpoint to talk to, plus the context window we must stay inside.
/// The endpoint for a cloud or network provider (None when the provider is the local engine, which has to be started instead).
pub(crate) fn remote_endpoint(st: &AppState, o: &db::Owner, s: &Settings) -> Option<R<Endpoint>> {
    match s.provider.as_str() {
        "anthropic" => Some(match secrets::get(&st.data_dir, &skey(o, "anthropic")) {
            Some(key) => Ok(Endpoint::Anthropic { base: "https://api.anthropic.com".into(), key, model: s.anthropic_model.clone(), extras: Extras::default() }),
            None => Err("Add your Anthropic API key in Settings.".into()),
        }),
        "openai" => {
            let key = secrets::get(&st.data_dir, &skey(o, "openai"));
            Some(Ok(Endpoint::openai(s.openai_base_url.clone(), key, s.openai_model.clone())))
        }
        p if p.starts_with("custom:") => {
            let id = &p["custom:".len()..];
            Some(match s.profiles.iter().find(|x| x.id == id) {
                Some(prof) => profile_endpoint(st, o, prof),
                None => Err("The selected Other API no longer exists. Pick another in Settings.".into()),
            })
        }
        _ => None,
    }
}

pub(crate) async fn resolve_endpoint(st: &Shared, o: &db::Owner, s: &Settings) -> R<(Endpoint, usize)> {
    if let Some(r) = remote_endpoint(st, o, s) {
        return r.map(|ep| (ep, s.context_tokens));
    }
    let (base, n_ctx) = llama::ensure_running(st, &s.local_model, s.context_tokens, s.local_gpu).await?;
    Ok((Endpoint::openai(base, None, "local".into()), s.context_tokens.min(n_ctx)))
}

fn pick_speaker(chat: &Chat, history: &[&Message], chars: &HashMap<String, Character>) -> String {
    let ids: Vec<&String> = chat.character_ids.iter().filter(|i| chars.contains_key(*i)).collect();
    let last = history.iter().rev().find_map(|m| m.character_id.as_ref());
    let round_robin = || match last.and_then(|l| ids.iter().position(|i| *i == l)) {
        Some(p) => ids[(p + 1) % ids.len()].clone(),
        None => ids[0].clone(),
    };
    match chat.turn_mode.as_str() {
        "random" if ids.len() > 1 => {
            let pool: Vec<&&String> = ids.iter().filter(|i| Some(**i) != last).collect();
            let n = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.subsec_nanos() as usize)
                .unwrap_or(0);
            (*pool[n % pool.len()]).clone()
        }
        "mention" => {
            if let Some(m) = history.last() {
                let text = m.content().to_lowercase();
                for id in &ids {
                    if Some(*id) == last {
                        continue;
                    }
                    let name = chars[*id].card.name.to_lowercase();
                    if !name.is_empty() && text.contains(&name) {
                        return (*id).clone();
                    }
                }
            }
            round_robin()
        }
        _ => round_robin(),
    }
}

struct BusyGuard {
    st: Shared,
    chat_id: i64,
    rid: String,
}

impl Drop for BusyGuard {
    fn drop(&mut self) {
        self.st.busy.lock().unwrap().remove(&self.chat_id);
        self.st.cancels.lock().unwrap().remove(&self.rid);
    }
}

async fn run_generation(
    st: &Shared,
    o: &db::Owner,
    rid: &str,
    chat_id: i64,
    speaker: Option<String>,
    regen: Option<i64>,
    cont: Option<i64>,
    cancel: &Notify,
) -> R<Message> {
    let (settings, chat, chars, msgs) = {
        let db = st.db.lock().unwrap();
        let mut settings = db::get_settings(&db, o);
        let chat = db::get_chat(&db, chat_id, o).map_err(e)?.ok_or("Chat not found")?;
        crate::extras::apply_world_persona(&db, o, &chat, &mut settings);
        crate::extras::apply_persona(&db, o, &mut settings);
        let mut chars = HashMap::new();
        for id in &chat.character_ids {
            if let Some(c) = db::get_character(&db, id, o).map_err(e)? {
                chars.insert(id.clone(), c);
            }
        }
        let msgs = db::list_messages(&db, chat_id).map_err(e)?;
        (settings, chat, chars, msgs)
    };
    if chars.is_empty() {
        return Err("This chat has no characters yet. Add one first.".into());
    }

    let (history, target): (Vec<&Message>, Option<&Message>) = match (regen, cont) {
        (Some(mid), _) => {
            let pos = msgs.iter().position(|m| m.id == mid).ok_or("Message not found")?;
            (msgs[..pos].iter().collect(), Some(&msgs[pos]))
        }
        // continuing: the whole chat is history, including the message being extended
        (None, Some(cid)) => {
            let last = msgs.last().ok_or("Message not found")?;
            if last.id != cid {
                return Err("Only the newest message can be continued.".into());
            }
            if last.role != "character" || last.character_id.is_none() {
                return Err("Only a character's message can be continued.".into());
            }
            (msgs.iter().collect(), Some(last))
        }
        (None, None) => (msgs.iter().collect(), None),
    };
    let continuing = cont.is_some() && regen.is_none();

    let speaker_id = match (target, speaker) {
        (Some(m), _) => m.character_id.clone().ok_or("Only character messages can be regenerated or continued")?,
        (None, Some(s)) => s,
        (None, None) => pick_speaker(&chat, &history, &chars),
    };
    let speaker_char = chars.get(&speaker_id).ok_or("That character isn't in this chat")?;

    let items: Vec<HistoryItem> = history
        .iter()
        .filter(|m| m.role != "system" && m.role != "note")
        .map(|m| {
            // a move to another room is told to the characters as narration
            if m.role == "travel" {
                return HistoryItem { speaker_id: None, name: "Narrator".into(), text: format!("[The scene moves to {}.]", m.content()) };
            }
            let is_user = m.role == "user";
            let name = if is_user {
                settings.user_name.clone()
            } else {
                m.character_id.as_ref().and_then(|i| chars.get(i)).map(|c| c.card.name.clone()).unwrap_or_else(|| "?".into())
            };
            HistoryItem {
                speaker_id: if is_user { None } else { m.character_id.clone() },
                name,
                text: m.content().to_string(),
            }
        })
        .collect();
    let others: Vec<(String, dorms_core::CharacterData)> = chat
        .character_ids
        .iter()
        .filter(|i| **i != speaker_id)
        .filter_map(|i| chars.get(i).map(|c| (i.clone(), c.card.clone())))
        .collect();
    emit(st, "dorms://gen", json!({ "request_id": rid, "chat_id": chat_id, "character_id": speaker_id, "kind": "loading", "continue_of": cont }));
    let (endpoint, context_tokens) = resolve_endpoint(st, o, &settings).await?;
    // the playbook's rules that run before the reply (a continued reply does not advance the story; nor does regenerating the opening message)
    let user_text = history.iter().rev().find(|m| m.role == "user").map(|m| m.content().to_string()).unwrap_or_default();
    let pturn = if continuing { None } else { crate::playbook::before_turn(st, o, &chat, &endpoint, &user_text, regen, !user_text.is_empty()).await };
    // the room, the texting style and the switched-on packs
    let extra = {
        let db = st.db.lock().unwrap();
        let recent: String = history.iter().rev().take(6).map(|m| m.content()).collect::<Vec<_>>().join("\n");
        crate::extras::extra_system(&db, &chat, o, &recent)
    };
    // a novel being written: this reply is a chapter
    let novel = crate::novel::running_directive(st, chat_id);
    let extra = match &novel {
        Some((d, _)) => format!("{extra}\n\n{d}"),
        None => extra,
    };
    let ps = PromptSettings {
        user_name: settings.user_name.clone(),
        user_description: settings.user_description.clone(),
        context_tokens,
        max_response_tokens: novel.as_ref().map_or(settings.max_tokens, |(_, t)| *t).min(context_tokens / 2),
        use_card_system_prompt: settings.use_card_system_prompt,
        default_system: Some(settings.default_system.clone()).filter(|s| !s.trim().is_empty()),
        default_scan_depth: 4,
        continue_last: continuing,
    };
    // lorebooks attached to the speaker work together with the book inside her card, and so do the ones attached to the world the chat is in
    let speaker_card = {
        let db = st.db.lock().unwrap();
        let world_books = db::chat_world(&db, &chat, o).ok().flatten().map(|w| w.lorebooks).unwrap_or_default();
        let mut card = crate::extras::card_with_lorebooks(&db, o, speaker_char, &world_books);
        // and the entries of the playbook's lorebooks that its state makes available right now
        let pe = crate::playbook::lore_for_chat(&db, &chat, o);
        if !pe.is_empty() {
            match card.character_book.as_mut() {
                Some(b) => b.entries.extend(pe),
                None => { let mut b = dorms_core::CharacterBook::from_value(&json!({ "entries": [] }), &mut vec![]); b.entries = pe; card.character_book = Some(b); }
            }
        }
        card
    };
    // a Transform a character is wearing in this chat changes who they are for this prompt only (the saved character is not touched)
    let worn = db::list_chat_transforms(&st.db.lock().unwrap(), chat_id).unwrap_or_default();
    let mut speaker_card = speaker_card;
    let mut others = others;
    if let Some(t) = worn.iter().find(|t| t.character_id == speaker_id) { crate::transform::apply(&mut speaker_card, t); }
    for (id, card) in others.iter_mut() { if let Some(t) = worn.iter().find(|t| &t.character_id == id) { crate::transform::apply(card, t); } }
    let prompt = build_prompt(&PromptInput {
        speaker_id: &speaker_id,
        speaker: &speaker_card,
        others: &others,
        history: &items,
        settings: &ps,
        group: chat.kind != "dm",
        trusted: speaker_char.trusted,
        extra_system: &extra,
    });
    emit(st, "dorms://gen", json!({ "request_id": rid, "chat_id": chat_id, "character_id": speaker_id, "kind": "start", "continue_of": cont }));

    let params = GenParams { temperature: settings.temperature, top_p: settings.top_p, max_tokens: ps.max_response_tokens };
    let full = llm::stream_chat(&st.http, &endpoint, &prompt, &params, cancel, |t| {
        emit(st, "dorms://gen", json!({ "request_id": rid, "chat_id": chat_id, "character_id": speaker_id, "kind": "token", "text": t, "continue_of": cont }));
    })
    .await?;

    // A continuation keeps its leading spacing (it may start a new paragraph); only a stray "Name:" is removed.
    let text = if continuing {
        let prefix = format!("{}:", speaker_char.card.name);
        let t = full.trim_start();
        if t.starts_with(&prefix) { t[prefix.len()..].trim_start().to_string() } else { full.clone() }
    } else {
        clean_reply(&full, &speaker_char.card.name)
    };
    // hidden [variable: add 3] lines of any switched-on mechanic pack are taken out and applied
    let text = {
        let db = st.db.lock().unwrap();
        let turns = db::list_messages(&db, chat_id).map(|m| m.iter().filter(|x| x.role == "character").count() as u64).unwrap_or(0) + u64::from(target.is_none());
        crate::extras::after_reply(st, &db, chat_id, o, &text, turns)
    };
    if text.trim().is_empty() {
        return Err("The model returned an empty reply. Try again, or raise the max length in Settings.".into());
    }
    // the playbook's rules that run after the reply, which can look at what was just written
    let after_state = match &pturn { Some(t) => Some(crate::playbook::after_turn(st, o, &chat, &endpoint, t, &user_text, &text).await), None => None };

    let msg = {
        let db = st.db.lock().unwrap();
        let m = match target {
            // extend the version being shown, in place
            Some(t) if continuing => {
                let mut swipes = t.swipes.clone();
                let idx = (t.swipe_index.max(0) as usize).min(swipes.len().saturating_sub(1));
                let joined = join_continuation(swipes.get(idx).map(String::as_str).unwrap_or(""), &text);
                if swipes.is_empty() {
                    swipes.push(joined);
                } else {
                    swipes[idx] = joined;
                }
                db::save_message_swipes(&db, t.id, &swipes, idx as i64).map_err(e)?;
                db::get_message(&db, t.id).map_err(e)?.ok_or("Message vanished")?
            }
            Some(t) => {
                let mut swipes = t.swipes.clone();
                swipes.push(text);
                let idx = swipes.len() as i64 - 1;
                db::save_message_swipes(&db, t.id, &swipes, idx).map_err(e)?;
                db::get_message(&db, t.id).map_err(e)?.ok_or("Message vanished")?
            }
            None => db::add_message(&db, chat_id, "character", Some(&speaker_id), &[text]).map_err(e)?,
        };
        if let Some(mut c) = db::get_character(&db, &speaker_id, o).map_err(e)? {
            c.last_used = db::now();
            let _ = db::save_character(&db, &c, o);
        }
        // the state is kept with the reply, so regenerating it reruns from before, and deleting it rewinds
        if let (Some(t), Some(a)) = (&pturn, &after_state) {
            let _ = crate::playbook::save_snapshot(&db, m.id, chat_id, &t.before, a, t.turn);
        }
        m
    };
    emit(st, "dorms://gen", json!({ "request_id": rid, "chat_id": chat_id, "character_id": speaker_id, "kind": "done", "message": msg, "continue_of": cont }));
    Ok(msg)
}

/// One full reply, with busy/cancel bookkeeping and error events.
pub(crate) async fn generate_once(st: &Shared, o: &db::Owner, chat_id: i64, speaker: Option<String>, regen: Option<i64>, cont: Option<i64>, rid: String) -> R<Message> {
    if !st.busy.lock().unwrap().insert(chat_id) {
        let err = "This chat is already generating a reply.".to_string();
        emit(st, "dorms://gen", json!({ "request_id": rid, "chat_id": chat_id, "kind": "error", "error": err }));
        return Err(err);
    }
    let cancel = Arc::new(Notify::new());
    st.cancels.lock().unwrap().insert(rid.clone(), cancel.clone());
    let _guard = BusyGuard { st: st.clone(), chat_id, rid: rid.clone() };
    let res = run_generation(st, o, &rid, chat_id, speaker, regen, cont, &cancel).await;
    if let Err(err) = &res {
        // a reply that didn't come must not have moved the story on
        crate::playbook::restore_pending(&st.db.lock().unwrap(), chat_id);
        emit(st, "dorms://gen", json!({ "request_id": rid, "chat_id": chat_id, "kind": "error", "error": err }));
    }
    res
}

/// Starts a reply in the background; progress arrives as `dorms://gen` events.
#[tauri::command]
pub fn generate(state: State<'_, Shared>, chat_id: i64, character_id: Option<String>, regenerate_message_id: Option<i64>, continue_message_id: Option<i64>) -> R<String> {
    let o = owner(&state)?;
    let rid = uid();
    let st: Shared = state.inner().clone();
    let r = rid.clone();
    tauri::async_runtime::spawn(async move {
        let _ = generate_once(&st, &o, chat_id, character_id, regenerate_message_id, continue_message_id, r).await;
    });
    Ok(rid)
}

#[tauri::command]
pub fn cancel_generation(state: State<'_, Shared>, request_id: String) {
    if let Some(n) = state.cancels.lock().unwrap().get(&request_id) {
        n.notify_one();
    }
}

#[tauri::command]
pub async fn test_provider(state: State<'_, Shared>) -> R<String> {
    let st: Shared = state.inner().clone();
    let o = owner(&st)?;
    let settings = db::get_settings(&st.db.lock().unwrap(), &o);
    let (ep, _) = resolve_endpoint(&st, &o, &settings).await?;
    let msgs = vec![
        dorms_core::prompt::ChatMsg { role: "system".into(), content: "Reply with one short friendly sentence.".into() },
        dorms_core::prompt::ChatMsg { role: "user".into(), content: "Say hello.".into() },
    ];
    let params = GenParams { temperature: 0.7, top_p: 0.95, max_tokens: 40 };
    let cancel = Notify::new();
    let text = llm::stream_chat(&st.http, &ep, &msgs, &params, &cancel, |_| {}).await?;
    Ok(text.trim().to_string())
}

/// Try a (possibly unsaved) Other API profile with a tiny request.
#[tauri::command]
pub async fn test_profile(state: State<'_, Shared>, profile: ApiProfile) -> R<String> {
    let st: Shared = state.inner().clone();
    let o = owner(&st)?;
    let ep = profile_endpoint(&st, &o, &profile)?;
    let msgs = vec![
        dorms_core::prompt::ChatMsg { role: "system".into(), content: "Reply with one short friendly sentence.".into() },
        dorms_core::prompt::ChatMsg { role: "user".into(), content: "Say hello.".into() },
    ];
    let params = GenParams { temperature: 0.7, top_p: 0.95, max_tokens: 40 };
    let text = llm::stream_chat(&st.http, &ep, &msgs, &params, &Notify::new(), |_| {}).await?;
    Ok(text.trim().to_string())
}

/// Ask an Other API which models it offers, so the user can pick instead of typing.
#[tauri::command]
pub async fn list_remote_models(state: State<'_, Shared>, profile: ApiProfile) -> R<Vec<String>> {
    let st: Shared = state.inner().clone();
    let mut p = profile;
    if p.model.trim().is_empty() {
        p.model = "model".into(); // not needed for listing
    }
    let o = owner(&st)?;
    let ep = profile_endpoint(&st, &o, &p)?;
    llm::list_remote_models(&st.http, &ep).await
}

// ---------------------------------------------------------------------------
// 3D crash guard
// ---------------------------------------------------------------------------

/// WebGL can hard-crash the web view on unsupported graphics setups, which JavaScript can't catch.
/// Before the first 3D attempt we drop a marker file; once a frame has rendered it is removed. If the
/// window dies in between, the next launch finds the marker and skips live 3D instead of crashing again.
/// Returns `false` when a previous attempt never finished.
#[tauri::command]
pub fn vrm_guard_begin(state: State<'_, Shared>) -> bool {
    let p = state.data_dir.join("vrm-guard");
    if p.exists() {
        return false;
    }
    let _ = std::fs::write(&p, b"1");
    true
}

/// `reset` is the user pressing "Try again"; otherwise the first frame rendered fine.
#[tauri::command]
pub fn vrm_guard_end(state: State<'_, Shared>) {
    let _ = std::fs::remove_file(state.data_dir.join("vrm-guard"));
}

// ---------------------------------------------------------------------------
// Auto chat (bots talking to each other)
// ---------------------------------------------------------------------------

fn stop_auto(st: &AppState, chat_id: i64) {
    if let Some(h) = st.autos.lock().unwrap().remove(&chat_id) {
        h.abort();
    }
}

async fn auto_loop(st: Shared, o: db::Owner, chat_id: i64) {
    loop {
        let chat = db::get_chat(&st.db.lock().unwrap(), chat_id, &o).ok().flatten();
        let Some(chat) = chat else { break };
        if !chat.auto_chat {
            break;
        }
        tokio::time::sleep(Duration::from_secs(chat.auto_interval_s.max(5) as u64)).await;

        // Stop after N bot-only turns in a row so an unattended channel can't
        // run (and burn power or API credit) forever.
        let trailing = {
            let db = st.db.lock().unwrap();
            let msgs = db::list_messages(&db, chat_id).unwrap_or_default();
            msgs.iter().rev().take_while(|m| m.role == "character").count() as i64
        };
        if trailing >= chat.max_auto_turns {
            let _ = db::set_auto_chat(&st.db.lock().unwrap(), chat_id, false);
            emit(&st, "dorms://auto-stopped", json!({ "chat_id": chat_id, "reason": "turn_limit" }));
            break;
        }
        if st.busy.lock().unwrap().contains(&chat_id) {
            continue;
        }
        if generate_once(&st, &o, chat_id, None, None, None, uid()).await.is_err() {
            let _ = db::set_auto_chat(&st.db.lock().unwrap(), chat_id, false);
            emit(&st, "dorms://auto-stopped", json!({ "chat_id": chat_id, "reason": "error" }));
            break;
        }
    }
    st.autos.lock().unwrap().remove(&chat_id);
}

#[tauri::command]
pub fn set_auto_chat(state: State<'_, Shared>, chat_id: i64, on: bool) -> R<()> {
    let o = owner(&state)?;
    let st: Shared = state.inner().clone();
    db::get_chat(&st.db.lock().unwrap(), chat_id, &o).map_err(e)?.ok_or("Chat not found")?;
    db::set_auto_chat(&st.db.lock().unwrap(), chat_id, on).map_err(e)?;
    stop_auto(&st, chat_id);
    if on {
        let s2 = st.clone();
        let h = tauri::async_runtime::spawn(auto_loop(s2, o, chat_id));
        st.autos.lock().unwrap().insert(chat_id, h);
    }
    Ok(())
}

#[cfg(test)]
mod voice_tests {
    use super::voice_url_ok;

    #[test]
    fn internet_voice_servers_need_https() {
        assert!(voice_url_ok("https://api.openai.com/v1").is_ok());
        assert!(voice_url_ok("https://api.groq.com/openai/v1").is_ok());
        assert!(voice_url_ok("http://voice.example.com/v1").is_err());
        assert!(voice_url_ok("http://8.8.8.8:8080/v1").is_err());
        assert!(voice_url_ok("ftp://example.com").is_err());
        assert!(voice_url_ok("not a url").is_err());
    }

    #[test]
    fn local_voice_servers_may_use_plain_http() {
        for u in ["http://127.0.0.1:8080/v1", "http://localhost:8080/v1", "http://192.168.1.20:9000/v1", "http://10.0.0.5/v1", "http://172.16.4.1/v1", "http://[::1]:8080/v1", "http://mybox.local:8080/v1"] {
            assert!(voice_url_ok(u).is_ok(), "{u} should be allowed");
        }
        assert!(voice_url_ok("http://172.32.0.1/v1").is_err());
    }
}
