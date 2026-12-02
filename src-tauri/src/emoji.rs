//! Custom emoji and stickers. An emoji is a small picture used inline as `:name:`; a sticker is a bigger picture sent as a whole message as
//! `[sticker: name]`. Each works everywhere or only in one room, like a server's own, and each has a short meaning so that the characters
//! know when to use it (they are told which ones the current room has, and may use them in their replies). The pictures are copies kept in
//! the app's data folder, never links to where they came from.

use serde::Serialize;
use tauri::{ipc::Request, State};

use crate::commands::{e, header, owner, raw_body, uid};
use crate::db::{self, EmojiItem, MAX_EMOJI, MAX_STICKERS};
use crate::Shared;

type R<T> = Result<T, String>;

/// How many emoji and stickers the characters are told about at most (the library can hold many more; each one told costs space in the prompt).
pub const PROMPT_EMOJI: usize = 60;
pub const PROMPT_STICKERS: usize = 24;


#[derive(Serialize)]
pub struct EmojiOut {
    #[serde(flatten)]
    pub item: EmojiItem,
    /// Where the picture is (the page turns it into something it can show).
    pub path: String,
}

fn out(st: &Shared, item: EmojiItem) -> EmojiOut {
    let path = st.data_dir.join(&item.file).to_string_lossy().into_owned();
    EmojiOut { item, path }
}

/// A name is lowercase letters, numbers and underscores, 2 to 24 of them (spaces and dashes become underscores).
pub fn clean_name(raw: &str) -> Option<String> {
    let n: String = raw.trim().to_lowercase().chars().map(|c| if c == ' ' || c == '-' { '_' } else { c }).filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_').collect();
    let n = n.trim_matches('_').chars().take(24).collect::<String>();
    if n.len() >= 2 { Some(n) } else { None }
}

fn clean_meaning(raw: &str) -> String {
    raw.chars().filter(|c| !c.is_control()).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ").chars().take(80).collect()
}

/// Tags: lowercase words (letters, numbers, dashes), up to 24 characters each and 12 to an item, without repeats.
pub fn clean_tags(raw: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in raw {
        let c: String = t.trim().to_lowercase().chars().map(|c| if c == ' ' || c == '_' { '-' } else { c }).filter(|c| c.is_alphanumeric() || *c == '-').collect();
        let c: String = c.trim_matches('-').chars().take(db::MAX_TAG_CHARS).collect();
        if !c.is_empty() && !out.contains(&c) && out.len() < db::MAX_EMOJI_TAGS { out.push(c); }
    }
    out
}

/// A folder's name: up to 40 characters, no control characters, not empty.
pub fn clean_folder_name(raw: &str) -> Option<String> {
    let n: String = raw.chars().filter(|c| !c.is_control()).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ").chars().take(40).collect();
    if n.is_empty() { None } else { Some(n) }
}

/// Where a picture came from and who made it: one short line of plain text.
pub fn clean_credit(raw: &str) -> String {
    raw.chars().filter(|c| !c.is_control()).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ").chars().take(160).collect()
}

fn check_room(db: &rusqlite::Connection, room_id: Option<i64>, o: &db::Owner) -> R<Option<i64>> {
    match room_id {
        None => Ok(None),
        Some(r) => if db::get_room(db, r, o).map_err(e)?.is_some() { Ok(Some(r)) } else { Err("That room doesn't exist any more.".into()) },
    }
}

#[tauri::command]
pub fn list_emoji(state: State<'_, Shared>) -> R<Vec<EmojiOut>> {
    let o = owner(&state)?;
    let items = db::list_emoji(&state.db.lock().unwrap(), &o).map_err(e)?;
    Ok(items.into_iter().map(|i| out(&state, i)).collect())
}

/// Add one: the picture comes as the body, the rest in headers (`x-kind`, `x-name`, `x-meaning`, `x-room-id`, `x-file-name`).
/// The picture can be any size of PNG, JPG, WebP or GIF: it is made into an emoji (or sticker) here (see `emojiconv.rs`), off the main thread
/// because a big animation takes a moment.
#[tauri::command]
pub async fn add_emoji(request: Request<'_>, state: State<'_, Shared>) -> R<EmojiOut> {
    let (name_raw, meaning_raw) = (header(&request, "x-name"), header(&request, "x-meaning"));
    let room_raw = header(&request, "x-room-id");
    let room_id = if room_raw.trim().is_empty() { None } else { Some(room_raw.trim().parse::<i64>().map_err(|_| "That room doesn't exist any more.")?) };
    let n = NewEmoji {
        kind: header(&request, "x-kind"), file_name: header(&request, "x-file-name"), name_raw, meaning_raw, room_id,
        folder_id: Some(header(&request, "x-folder-id")).filter(|f| !f.trim().is_empty()),
        tags: header(&request, "x-tags").split(',').map(str::to_string).collect(), credit: header(&request, "x-credit"),
        bytes: raw_body(&request)?.to_vec(),   // a copy, because the request can't be held across the wait inside
        unique: false,
    };
    add_emoji_core(state.inner(), n).await
}

/// Everything needed to add one picture to the library.
pub struct NewEmoji {
    pub kind: String,
    pub file_name: String,
    pub name_raw: String,
    pub meaning_raw: String,
    pub room_id: Option<i64>,
    pub folder_id: Option<String>,
    pub tags: Vec<String>,
    pub credit: String,
    pub bytes: Vec<u8>,
    /// True to make the name unique by adding a number when it is taken (instead of refusing), as when saving from emoji.gg.
    pub unique: bool,
}

/// Makes the picture into an emoji or sticker (off the main thread) and adds it to the library, at the end, in the folder given if it is one of the person's.
pub async fn add_emoji_core(st: &Shared, n: NewEmoji) -> R<EmojiOut> {
    let o = owner(st)?;
    let kind = n.kind;
    if kind != "emoji" && kind != "sticker" {
        return Err("Choose emoji or sticker.".into());
    }
    let (limit, what) = if kind == "emoji" { (MAX_EMOJI, "emoji") } else { (MAX_STICKERS, "stickers") };
    let (kind_c, bytes_c) = (kind.clone(), n.bytes);
    let (bytes, ext) = tauri::async_runtime::spawn_blocking(move || crate::emojiconv::to_emoji(&bytes_c, &kind_c)).await.map_err(e)??;
    let stem = std::path::Path::new(&n.file_name).file_stem().and_then(|x| x.to_str()).unwrap_or("").to_string();
    let wanted = if n.name_raw.trim().is_empty() { stem } else { n.name_raw };
    let mut name = clean_name(&wanted).ok_or("Give it a name of 2 to 24 letters or numbers.")?;
    let db = st.db.lock().unwrap();
    let room_id = check_room(&db, n.room_id, &o)?;
    if db::list_emoji(&db, &o).map_err(e)?.iter().filter(|i| i.kind == kind).count() >= limit {
        return Err(format!("That's the limit: {limit} {what}. Remove one first."));
    }
    if n.unique {
        let base: String = name.chars().take(21).collect();
        let mut k = 2;
        while db::emoji_name_taken(&db, &kind, &name, room_id, "", &o).map_err(e)? && k < 100 { name = format!("{base}_{k}"); k += 1; }
    }
    if db::emoji_name_taken(&db, &kind, &name, room_id, "", &o).map_err(e)? {
        return Err(format!("There is already {} called \"{name}\" {}.", if kind == "emoji" { "an emoji" } else { "a sticker" }, if room_id.is_some() { "in that room" } else { "that works everywhere" }));
    }
    let id = uid();
    let rel = format!("media/emoji-{id}.{ext}");
    std::fs::write(st.data_dir.join(&rel), bytes).map_err(e)?;
    // filed in the folder given (if it is one of this person's), at the end of the library
    let folder_id = match n.folder_id { Some(f) => db::list_emoji_folders(&db, &o).map_err(e)?.into_iter().find(|x| x.id == f.trim()).map(|x| x.id), None => None };
    let pos = db::list_emoji(&db, &o).map_err(e)?.iter().map(|i| i.pos).max().map_or(0, |m| m + 1);
    let item = EmojiItem { id, kind, name, meaning: clean_meaning(&n.meaning_raw), file: rel, room_id, created_at: db::now(), folder_id, pos, tags: clean_tags(&n.tags), ai_hidden: false, credit: clean_credit(&n.credit) };
    db::save_emoji(&db, &item, &o).map_err(e)?;
    Ok(out(st, item))
}

/// Rename it, change what it means, or change where it works (`room_id` empty = everywhere).
#[tauri::command]
pub fn update_emoji(state: State<'_, Shared>, id: String, name: String, meaning: String, room_id: Option<i64>, tags: Option<Vec<String>>, ai_hidden: Option<bool>) -> R<EmojiOut> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    let mut it = db::get_emoji(&db, &id, &o).map_err(e)?.ok_or("That one doesn't exist any more.")?;
    let name = clean_name(&name).ok_or("Give it a name of 2 to 24 letters or numbers.")?;
    let room_id = check_room(&db, room_id, &o)?;
    if db::emoji_name_taken(&db, &it.kind, &name, room_id, &it.id, &o).map_err(e)? {
        return Err(format!("There is already one called \"{name}\" {}.", if room_id.is_some() { "in that room" } else { "that works everywhere" }));
    }
    it.name = name;
    it.meaning = clean_meaning(&meaning);
    it.room_id = room_id;
    if let Some(t) = tags { it.tags = clean_tags(&t); }
    if let Some(h) = ai_hidden { it.ai_hidden = h; }
    db::save_emoji(&db, &it, &o).map_err(e)?;
    Ok(out(&state, it))
}

#[tauri::command]
pub fn delete_emoji(state: State<'_, Shared>, id: String) -> R<()> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    if let Some(it) = db::get_emoji(&db, &id, &o).map_err(e)? {
        let _ = std::fs::remove_file(state.data_dir.join(&it.file));
        db::delete_emoji(&db, &id, &o).map_err(e)?;
    }
    Ok(())
}

/// Puts emoji and stickers in a folder (`folder_id` empty: out of any folder), at the end of it, in the order given.
#[tauri::command]
pub fn move_emoji(state: State<'_, Shared>, ids: Vec<String>, folder_id: Option<String>) -> R<()> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    if let Some(f) = &folder_id {
        if !db::list_emoji_folders(&db, &o).map_err(e)?.iter().any(|x| &x.id == f) { return Err("That folder doesn't exist any more.".into()); }
    }
    let mut next = db::list_emoji(&db, &o).map_err(e)?.iter().map(|i| i.pos).max().map_or(0, |m| m + 1);
    for id in ids.iter().take(2000) {
        if let Some(mut it) = db::get_emoji(&db, id, &o).map_err(e)? {
            it.folder_id = folder_id.clone(); it.pos = next; next += 1;
            db::save_emoji(&db, &it, &o).map_err(e)?;
        }
    }
    Ok(())
}

/// Puts the given emoji and stickers in the given order among themselves: they take the places they already held, so what is not listed does not move.
#[tauri::command]
pub fn reorder_emoji(state: State<'_, Shared>, ids: Vec<String>) -> R<()> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    let mut items: Vec<EmojiItem> = Vec::new();
    for id in ids.iter().take(2000) {
        if let Some(it) = db::get_emoji(&db, id, &o).map_err(e)? { if !items.iter().any(|x| x.id == it.id) { items.push(it); } }
    }
    let mut slots: Vec<i64> = items.iter().map(|i| i.pos).collect();
    slots.sort_unstable();
    // equal places (items made before they were ordered) are spread so the new order is kept
    for k in 1..slots.len() { if slots[k] <= slots[k - 1] { slots[k] = slots[k - 1] + 1; } }
    let top = db::list_emoji(&db, &o).map_err(e)?.iter().filter(|i| !items.iter().any(|x| x.id == i.id)).map(|i| i.pos).max().unwrap_or(-1);
    if slots.first().map_or(false, |f| *f <= top) { let shift = top + 1 - slots[0]; for s in slots.iter_mut() { *s += shift; } }
    for (it, pos) in items.iter_mut().zip(slots) { it.pos = pos; db::save_emoji(&db, it, &o).map_err(e)?; }
    Ok(())
}

#[tauri::command]
pub fn list_emoji_folders(state: State<'_, Shared>) -> R<Vec<db::EmojiFolder>> {
    db::list_emoji_folders(&state.db.lock().unwrap(), &owner(&state)?).map_err(e)
}

/// Makes a folder (inside another one if `parent_id` is given), at the end.
#[tauri::command]
pub fn create_emoji_folder(state: State<'_, Shared>, name: String, parent_id: Option<String>) -> R<db::EmojiFolder> {
    let o = owner(&state)?;
    let name = clean_folder_name(&name).ok_or("Give the folder a name.")?;
    let db = state.db.lock().unwrap();
    let all = db::list_emoji_folders(&db, &o).map_err(e)?;
    if all.len() >= db::MAX_EMOJI_FOLDERS { return Err(format!("The library can have {} folders. Remove one first.", db::MAX_EMOJI_FOLDERS)); }
    if let Some(p) = &parent_id { if !all.iter().any(|f| &f.id == p) { return Err("That folder doesn't exist any more.".into()); } }
    if all.iter().any(|f| f.parent_id == parent_id && f.name.eq_ignore_ascii_case(&name)) { return Err("There is already a folder with that name here.".into()); }
    let f = db::EmojiFolder { id: uid(), parent_id, name, pos: all.iter().map(|f| f.pos).max().map_or(0, |m| m + 1), created_at: db::now() };
    db::save_emoji_folder(&db, &f, &o).map_err(e)?;
    Ok(f)
}

/// Renames a folder and/or moves it into another folder (or to the top). A folder can't go inside itself or inside one of its own folders.
#[tauri::command]
pub fn update_emoji_folder(state: State<'_, Shared>, id: String, name: String, parent_id: Option<String>) -> R<db::EmojiFolder> {
    let o = owner(&state)?;
    let name = clean_folder_name(&name).ok_or("Give the folder a name.")?;
    let db = state.db.lock().unwrap();
    let all = db::list_emoji_folders(&db, &o).map_err(e)?;
    let mut f = all.iter().find(|f| f.id == id).cloned().ok_or("That folder doesn't exist any more.")?;
    if let Some(p) = &parent_id {
        if !all.iter().any(|x| &x.id == p) { return Err("That folder doesn't exist any more.".into()); }
        if db::emoji_folder_inside(&all, &id, p) { return Err("A folder can't go inside itself.".into()); }
    }
    if all.iter().any(|x| x.id != id && x.parent_id == parent_id && x.name.eq_ignore_ascii_case(&name)) { return Err("There is already a folder with that name there.".into()); }
    if f.parent_id != parent_id { f.pos = all.iter().map(|x| x.pos).max().map_or(0, |m| m + 1); }
    f.name = name; f.parent_id = parent_id;
    db::save_emoji_folder(&db, &f, &o).map_err(e)?;
    Ok(f)
}

/// Puts the given folders in the given order among themselves (the same way `reorder_emoji` does).
#[tauri::command]
pub fn reorder_emoji_folders(state: State<'_, Shared>, ids: Vec<String>) -> R<()> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    let all = db::list_emoji_folders(&db, &o).map_err(e)?;
    let mut fs: Vec<db::EmojiFolder> = Vec::new();
    for id in ids.iter().take(500) { if let Some(f) = all.iter().find(|f| &f.id == id) { if !fs.iter().any(|x| x.id == f.id) { fs.push(f.clone()); } } }
    let mut slots: Vec<i64> = fs.iter().map(|f| f.pos).collect();
    slots.sort_unstable();
    for k in 1..slots.len() { if slots[k] <= slots[k - 1] { slots[k] = slots[k - 1] + 1; } }
    for (f, pos) in fs.iter_mut().zip(slots) { f.pos = pos; db::save_emoji_folder(&db, f, &o).map_err(e)?; }
    Ok(())
}

/// Takes a folder away; what was in it (emoji, stickers and folders) moves up, nothing is deleted.
#[tauri::command]
pub fn delete_emoji_folder(state: State<'_, Shared>, id: String) -> R<()> {
    let o = owner(&state)?;
    db::delete_emoji_folder(&state.db.lock().unwrap(), &id, &o).map_err(e)
}

/// What the characters are told about the emoji and stickers they have in this room.
pub fn prompt_block(items: &[EmojiItem], room: Option<i64>) -> String {
    // what is hidden from the characters stays out, and they are told about a limited number (each one costs space in their prompt), in library order
    let avail: Vec<&EmojiItem> = db::emoji_available(items, room).into_iter().filter(|i| !i.ai_hidden).collect();
    let line = |i: &&EmojiItem, fmt: String| if i.meaning.is_empty() { fmt } else { format!("{fmt} ({})", i.meaning) };
    let emoji: Vec<String> = avail.iter().filter(|i| i.kind == "emoji").take(PROMPT_EMOJI).map(|i| line(i, format!(":{}:", i.name))).collect();
    let stickers: Vec<String> = avail.iter().filter(|i| i.kind == "sticker").take(PROMPT_STICKERS).map(|i| line(i, format!("[sticker: {}]", i.name))).collect();
    if emoji.is_empty() && stickers.is_empty() {
        return String::new();
    }
    let mut s = String::from("Custom emoji and stickers are available in this chat. Use them now and then, only when one truly fits the moment, the way a person would; never use one that is not listed.");
    if !emoji.is_empty() {
        s.push_str(&format!("\nEmoji (write the name between colons inside your sentence): {}", emoji.join(", ")));
    }
    if !stickers.is_empty() {
        s.push_str(&format!("\nStickers (to send one, write it on a line of its own, like [sticker: name]): {}", stickers.join(", ")));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_small_clean_and_safe() {
        assert_eq!(clean_name("Party Time").as_deref(), Some("party_time"));
        assert_eq!(clean_name("  Wave-2!  ").as_deref(), Some("wave_2"));
        assert_eq!(clean_name("../../etc").as_deref(), Some("etc"));
        assert_eq!(clean_name("a"), None);
        assert_eq!(clean_name("___"), None);
        assert_eq!(clean_name(&"x".repeat(60)).unwrap().len(), 24);
        assert_eq!(clean_name("Ünïcode").as_deref(), Some("ncode"));
    }

    #[test]
    fn what_a_character_is_told_lists_only_what_the_room_has() {
        let it = |kind: &str, name: &str, meaning: &str, room: Option<i64>| EmojiItem { id: name.into(), kind: kind.into(), name: name.into(), meaning: meaning.into(), file: "f.png".into(), room_id: room, created_at: 0, ..Default::default() };
        let items = vec![it("emoji", "party", "celebration", None), it("emoji", "stove", "cooking", Some(7)), it("sticker", "shrug", "I don't know", None), it("sticker", "bow", "", Some(7))];
        let none = prompt_block(&items, None);
        assert!(none.contains(":party: (celebration)") && none.contains("[sticker: shrug] (I don't know)"));
        assert!(!none.contains("stove") && !none.contains("bow"), "what is tied to a room is not offered outside it");
        let kitchen = prompt_block(&items, Some(7));
        assert!(kitchen.contains(":stove: (cooking)") && kitchen.contains("[sticker: bow]") && !kitchen.contains("bow ("), "no meaning, no brackets");
        assert_eq!(prompt_block(&[], Some(7)), "");
        assert_eq!(prompt_block(&[it("emoji", "stove", "", Some(7))], None), "", "nothing available means nothing is said");
    }

    #[test]
    fn tags_are_clean_short_and_not_repeated() {
        let raw: Vec<String> = ["  Cute ", "cute", "Blue Cat", "#x#", "", "a_b", "ÜBER"].iter().map(|s| s.to_string()).collect();
        assert_eq!(clean_tags(&raw), vec!["cute", "blue-cat", "x", "a-b", "über"]);
        let many: Vec<String> = (0..30).map(|n| format!("t{n}")).collect();
        assert_eq!(clean_tags(&many).len(), db::MAX_EMOJI_TAGS);
        assert_eq!(clean_tags(&["x".repeat(60)])[0].chars().count(), db::MAX_TAG_CHARS);
        assert_eq!(clean_folder_name("  My   folder\n ").as_deref(), Some("My folder"));
        assert_eq!(clean_folder_name("   "), None);
        assert_eq!(clean_folder_name(&"y".repeat(90)).unwrap().chars().count(), 40);
        assert_eq!(clean_credit("  emoji.gg\n by   someone "), "emoji.gg by someone");
    }

    #[test]
    fn characters_are_told_only_about_the_ones_they_may_use_and_only_so_many() {
        let it = |name: String, hidden: bool| EmojiItem { id: name.clone(), kind: "emoji".into(), name, file: "f.png".into(), ai_hidden: hidden, ..Default::default() };
        let mut items: Vec<EmojiItem> = (0..90).map(|n| it(format!("e{n:02}"), false)).collect();
        items[0].ai_hidden = true;
        let p = prompt_block(&items, None);
        assert!(!p.contains(":e00:"), "a hidden one is not mentioned");
        assert!(p.contains(":e01:") && p.contains(&format!(":e{:02}:", PROMPT_EMOJI)), "they are told up to the limit, in library order");
        assert!(!p.contains(&format!(":e{:02}:", PROMPT_EMOJI + 1)), "and no more than that");
        let all_hidden: Vec<EmojiItem> = vec![it("zz".into(), true)];
        assert_eq!(prompt_block(&all_hidden, None), "");
    }
}
