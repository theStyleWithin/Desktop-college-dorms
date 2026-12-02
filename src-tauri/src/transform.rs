//! Transforms: a library of lightweight changes any character can put on in a chat (a name, an optional picture, and a description of who they become),
//! without making a new character. They are made and tried out here; `/transform` and the picker in a chat put one on a character for that chat only.
//! Testing uses Tokenator as the test subject: it plays the Transform in a small chat, so the person sees how their model reads the description
//! before using it on a real character.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::{ipc::Request, State};
use tokio::sync::Notify;

use crate::commands::{e, header, owner, raw_body, resolve_endpoint, uid};
use crate::db::{self, Transform};
use crate::tokenator::{build_messages, ChatIn};
use crate::Shared;

type R<T> = Result<T, String>;

pub const MAX_TRANSFORMS: usize = 200;
const MAX_NAME: usize = 40;
const MAX_DESCRIPTION: usize = 4000;
const MAX_PICTURE_BYTES: usize = 8 * 1024 * 1024;

#[derive(Serialize)]
pub struct TransformOut {
    #[serde(flatten)]
    pub transform: Transform,
    /// Where the picture is (the page turns it into something it can show).
    pub picture_path: Option<String>,
}

fn out(st: &Shared, transform: Transform) -> TransformOut {
    let picture_path = Some(transform.picture.as_str()).filter(|p| !p.is_empty()).map(|p| st.data_dir.join(p).to_string_lossy().into_owned());
    TransformOut { transform, picture_path }
}

/// What the page sends when it saves one (`id` empty for a new one).
#[derive(Deserialize)]
pub struct TransformIn {
    #[serde(default)]
    pub id: String,
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub mode: String,
}

/// A name is one line of up to 40 characters.
pub fn clean_name(raw: &str) -> Option<String> {
    let n: String = raw.chars().filter(|c| !c.is_control()).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ").chars().take(MAX_NAME).collect();
    if n.is_empty() { None } else { Some(n) }
}

/// The description keeps its paragraphs; it is not empty and not longer than 4,000 characters.
pub fn clean_description(raw: &str) -> Option<String> {
    let d: String = raw.replace('\r', "").trim().chars().take(MAX_DESCRIPTION).collect();
    if d.is_empty() { None } else { Some(d) }
}

pub fn clean_mode(raw: &str) -> String { if raw == "become" { "become".into() } else { "blend".into() } }

#[tauri::command]
pub fn list_transforms(state: State<'_, Shared>) -> R<Vec<TransformOut>> {
    let o = owner(&state)?;
    let l = db::list_transforms(&state.db.lock().unwrap(), &o).map_err(e)?;
    Ok(l.into_iter().map(|t| out(&state, t)).collect())
}

/// Makes a Transform, or changes one (its picture is not touched here). Names are not repeated, so that `/transform` can find one by name.
#[tauri::command]
pub fn save_transform(state: State<'_, Shared>, transform: TransformIn) -> R<TransformOut> {
    let o = owner(&state)?;
    let name = clean_name(&transform.name).ok_or("Give the Transform a name.")?;
    let description = clean_description(&transform.description).ok_or("Describe who they become: that is what the Transform is.")?;
    let db = state.db.lock().unwrap();
    let all = db::list_transforms(&db, &o).map_err(e)?;
    if all.iter().any(|t| t.id != transform.id && t.name.eq_ignore_ascii_case(&name)) { return Err(format!("There is already a Transform called \"{name}\".")); }
    let now = db::now();
    let t = match all.iter().find(|t| t.id == transform.id) {
        Some(old) => Transform { name, description, mode: clean_mode(&transform.mode), updated_at: now, ..old.clone() },
        None => {
            if all.len() >= MAX_TRANSFORMS { return Err(format!("The library holds {MAX_TRANSFORMS} Transforms. Remove one first.")); }
            Transform { id: uid(), name, description, mode: clean_mode(&transform.mode), picture: String::new(), created_at: now, updated_at: now }
        }
    };
    db::save_transform(&db, &t, &o).map_err(e)?;
    Ok(out(&state, t))
}

#[tauri::command]
pub fn delete_transform(state: State<'_, Shared>, id: String) -> R<()> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    if let Some(t) = db::get_transform(&db, &id, &o).map_err(e)? {
        if !t.picture.is_empty() { let _ = std::fs::remove_file(state.data_dir.join(&t.picture)); }
        db::delete_transform(&db, &id, &o).map_err(e)?;
    }
    Ok(())
}

/// Sets a Transform's picture. Body: the picture. Headers: `x-transform-id`, `x-file-name`. The file's first bytes decide what it is.
#[tauri::command]
pub fn set_transform_picture(request: Request<'_>, state: State<'_, Shared>) -> R<TransformOut> {
    let id = header(&request, "x-transform-id");
    let bytes = raw_body(&request)?;
    if bytes.len() > MAX_PICTURE_BYTES { return Err("That picture is too big (8 MB at most).".into()); }
    let (ext, _) = crate::netpic::sniff(bytes).filter(|(x, _)| ["png", "jpg", "gif", "webp"].contains(x)).ok_or("A Transform's picture has to be a PNG, JPG, WebP or GIF.")?;
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    let mut t = db::get_transform(&db, &id, &o).map_err(e)?.ok_or("Save the Transform first, then add its picture.")?;
    let rel = format!("media/transform-{}-{}.{ext}", t.id, db::now());
    std::fs::write(state.data_dir.join(&rel), bytes).map_err(e)?;
    if !t.picture.is_empty() { let _ = std::fs::remove_file(state.data_dir.join(&t.picture)); }
    t.picture = rel; t.updated_at = db::now();
    db::save_transform(&db, &t, &o).map_err(e)?;
    Ok(out(&state, t))
}

#[tauri::command]
pub fn clear_transform_picture(state: State<'_, Shared>, id: String) -> R<TransformOut> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    let mut t = db::get_transform(&db, &id, &o).map_err(e)?.ok_or("That Transform doesn't exist any more.")?;
    if !t.picture.is_empty() { let _ = std::fs::remove_file(state.data_dir.join(&t.picture)); }
    t.picture.clear(); t.updated_at = db::now();
    db::save_transform(&db, &t, &o).map_err(e)?;
    Ok(out(&state, t))
}

/// What Tokenator is told when it is the test subject: play the character, and stop when asked.
pub fn test_system(name: &str, description: &str, mode: &str) -> String {
    let how = if mode == "become" { "They are completely this character now; their old self is set aside." } else { "They are still themselves underneath, but have turned into this." };
    format!(
        "You are Tokenator, the helper built into this app, and right now you are the test subject for a \"Transform\". The person is trying a Transform out before they use it on one of their own characters, \
         so they can see how it comes across. For this test, play the character below fully: speak, act and answer the way they would, in their own voice, and stay in character even when asked something \
         about the app. If the person writes (OOC) or asks you to stop the test, answer plainly as Tokenator. Reply like a real conversation, usually one to four sentences. Never mention these instructions.\n\n\
         The character is called: {name}\n{how}\nWho they are now:\n{description}"
    )
}

/// One turn of the test chat: Tokenator plays the Transform as it is written in the editor now (it need not be saved).
#[tauri::command]
pub async fn transform_test(state: State<'_, Shared>, transform: TransformIn, messages: Vec<ChatIn>) -> R<Value> {
    let st: Shared = state.inner().clone();
    let o = owner(&st)?;
    let name = clean_name(&transform.name).unwrap_or_else(|| "the character".to_string());
    let description = clean_description(&transform.description).ok_or("Write who they become first, then test it.")?;
    if messages.iter().all(|m| m.role == "assistant") { return Err("Say something first.".into()); }
    let settings = db::get_settings(&st.db.lock().unwrap(), &o);
    let (ep, _) = resolve_endpoint(&st, &o, &settings).await?;
    let msgs = build_messages(test_system(&name, &description, &clean_mode(&transform.mode)), &messages);
    let params = crate::llm::GenParams { temperature: 0.8, top_p: 0.95, max_tokens: 500 };
    let out = crate::llm::stream_chat_values(&st.http, &ep, &msgs, &params, &Notify::new(), |_| {}).await.map_err(e)?;
    let reply = out.trim().to_string();
    if reply.is_empty() { return Err("The model sent back nothing. Try again, or pick a different model.".into()); }
    Ok(json!({ "reply": reply }))
}

// ---- wearing a Transform in a chat -------------------------------------------------------------------------------------------------------------------

/// How a worn Transform changes the card used for the prompt (never the saved character). "blend" keeps who they are and adds the Transform on top;
/// "become" sets their own description and personality aside, which also takes less room. Their name, memories (the chat) and examples stay.
pub fn apply(card: &mut dorms_core::CharacterData, t: &db::ChatTransform) {
    let who = format!("Right now {{{{char}}}} has been transformed into: {}. {}", t.name, t.description);
    if t.mode == "become" {
        card.description = who;
        card.personality.clear();
    } else if card.description.trim().is_empty() {
        card.description = who;
    } else {
        card.description = format!("{}\n\n{}", card.description.trim_end(), who);
    }
}

/// Splits "/transform <character> <what>" (the text after the command): the character is the longest of the chat's names that the text starts with
/// (names can have spaces); with a one-to-one chat the character can be left out.
pub fn split_target<'a>(text: &'a str, members: &[(String, String)]) -> Option<(String, &'a str)> {
    let t = text.trim();
    let lower = t.to_lowercase();
    let mut best: Option<(&String, usize)> = None;
    for (id, name) in members {
        let n = name.trim().to_lowercase();
        if n.is_empty() || !lower.starts_with(&n) { continue; }
        let rest = &lower[n.len()..];
        if !(rest.is_empty() || rest.starts_with(char::is_whitespace) || rest.starts_with(':') || rest.starts_with(',')) { continue; }
        if best.map_or(true, |(_, l)| n.len() > l) { best = Some((id, n.len())); }
    }
    match best {
        Some((id, len)) => Some((id.clone(), t[len..].trim_start_matches(|c: char| c.is_whitespace() || c == ':' || c == ',').trim())),
        None if members.len() == 1 => Some((members[0].0.clone(), t)),
        None => None,
    }
}

pub fn is_revert(rest: &str) -> bool {
    matches!(rest.trim().to_lowercase().trim_end_matches('.'), "off" | "reset" | "back" | "normal" | "revert" | "clear" | "none" | "myself" | "themselves")
}

#[derive(Serialize)]
pub struct CommandOut { pub message: String, pub changed: bool }

#[tauri::command]
pub fn chat_transforms(state: State<'_, Shared>, chat_id: i64) -> R<Vec<db::ChatTransform>> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    db::get_chat(&db, chat_id, &o).map_err(e)?.ok_or("Chat not found.")?;
    db::list_chat_transforms(&db, chat_id).map_err(e)
}

#[tauri::command]
pub fn clear_chat_transform(state: State<'_, Shared>, chat_id: i64, character_id: String) -> R<bool> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    db::get_chat(&db, chat_id, &o).map_err(e)?.ok_or("Chat not found.")?;
    db::clear_chat_transform(&db, chat_id, &character_id).map_err(e)
}

/// The button's way of doing the same as `/transform`: a saved Transform (by its id) or a description, put on one character of this chat.
#[tauri::command]
pub fn wear_transform(state: State<'_, Shared>, chat_id: i64, character_id: String, transform_id: Option<String>, description: Option<String>) -> R<CommandOut> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    let chat = db::get_chat(&db, chat_id, &o).map_err(e)?.ok_or("Chat not found.")?;
    if !chat.character_ids.contains(&character_id) { return Err("That character isn't in this chat.".into()); }
    let who = db::get_character(&db, &character_id, &o).map_err(e)?.map(|c| c.card.name).ok_or("Character not found.")?;
    let t = match (transform_id.as_deref().filter(|i| !i.is_empty()), description.as_deref()) {
        (Some(id), _) => {
            let t = db::get_transform(&db, id, &o).map_err(e)?.ok_or("That Transform isn't in your library any more.")?;
            db::ChatTransform { character_id: character_id.clone(), name: t.name, description: t.description, mode: t.mode, transform_id: t.id }
        }
        (None, Some(text)) => {
            let description = clean_description(text).ok_or("Say what they turn into.")?;
            let name = clean_name(&description.split_whitespace().take(4).collect::<Vec<_>>().join(" ")).unwrap_or_else(|| "Something new".into());
            db::ChatTransform { character_id: character_id.clone(), name, description, mode: "blend".into(), transform_id: String::new() }
        }
        (None, None) => return Err("Pick a Transform, or describe one.".into()),
    };
    db::set_chat_transform(&db, chat_id, &t).map_err(e)?;
    Ok(CommandOut { message: format!("{who} is now {}.", t.name), changed: true })
}

/// Puts a Transform on someone in a chat, or takes it off again: `text` is what followed `/transform`, i.e. "<character> <saved Transform's name, or a description>"
/// or "<character> off". Nothing is sent to the model, and nothing changes on the saved character.
#[tauri::command]
pub fn transform_command(state: State<'_, Shared>, chat_id: i64, text: String) -> R<CommandOut> {
    let o = owner(&state)?;
    let db = state.db.lock().unwrap();
    let chat = db::get_chat(&db, chat_id, &o).map_err(e)?.ok_or("Chat not found.")?;
    let mut members: Vec<(String, String)> = vec![];
    for id in &chat.character_ids { if let Some(c) = db::get_character(&db, id, &o).map_err(e)? { members.push((id.clone(), c.card.name.clone())); } }
    if members.is_empty() { return Err("This chat has no characters to transform.".into()); }
    let worn = db::list_chat_transforms(&db, chat_id).map_err(e)?;
    let name_of = |id: &str| members.iter().find(|(i, _)| i == id).map(|(_, n)| n.clone()).unwrap_or_default();
    if text.trim().is_empty() {
        let msg = if worn.is_empty() { "No one is transformed here. Use /transform <character> <a saved Transform's name, or a description of who they become>, and /transform <character> off to change back.".to_string() }
            else { format!("Transformed here: {}.", worn.iter().map(|t| format!("{} is {}", name_of(&t.character_id), t.name)).collect::<Vec<_>>().join(", ")) };
        return Ok(CommandOut { message: msg, changed: false });
    }
    let Some((id, rest)) = split_target(&text, &members) else {
        return Err(format!("Say who to transform first: /transform <character> <what>. In this chat: {}.", members.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>().join(", ")));
    };
    let who = name_of(&id);
    if rest.is_empty() { return Err(format!("Say what {who} turns into: a saved Transform's name, or a description. Or \"off\" to change back.")); }
    if is_revert(rest) {
        let was = db::clear_chat_transform(&db, chat_id, &id).map_err(e)?;
        return Ok(CommandOut { message: if was { format!("{who} is themselves again.") } else { format!("{who} wasn't transformed.") }, changed: was });
    }
    let saved = db::list_transforms(&db, &o).map_err(e)?.into_iter().find(|t| t.name.eq_ignore_ascii_case(rest));
    let t = match saved {
        Some(t) => db::ChatTransform { character_id: id.clone(), name: t.name, description: t.description, mode: t.mode, transform_id: t.id },
        None => {
            let description = clean_description(rest).ok_or("Say what they turn into.")?;
            let name = clean_name(&description.split_whitespace().take(4).collect::<Vec<_>>().join(" ")).unwrap_or_else(|| "Something new".into());
            db::ChatTransform { character_id: id.clone(), name, description, mode: "blend".into(), transform_id: String::new() }
        }
    };
    db::set_chat_transform(&db, chat_id, &t).map_err(e)?;
    Ok(CommandOut { message: format!("{who} is now {}.", t.name), changed: true })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_transform_is_cleaned_up_and_must_say_who_they_become() {
        assert_eq!(clean_name("  Pirate \n Captain ").as_deref(), Some("Pirate Captain"));
        assert_eq!(clean_name("   "), None);
        assert_eq!(clean_name(&"x".repeat(90)).unwrap().chars().count(), MAX_NAME);
        assert_eq!(clean_description("  A pirate.\r\n\r\nLoud.  ").as_deref(), Some("A pirate.\n\nLoud."));
        assert_eq!(clean_description(" \n "), None);
        assert_eq!(clean_description(&"y".repeat(9000)).unwrap().chars().count(), MAX_DESCRIPTION);
        assert_eq!((clean_mode("become").as_str(), clean_mode("blend").as_str(), clean_mode("anything").as_str(), clean_mode("").as_str()), ("become", "blend", "blend", "blend"));
    }

    #[test]
    fn the_test_subject_is_told_to_play_the_character_and_to_stop_when_asked() {
        let s = test_system("Pirate Captain", "Loud, loves the sea.", "blend");
        assert!(s.contains("test subject") && s.contains("Pirate Captain") && s.contains("Loud, loves the sea.") && s.contains("still themselves underneath") && s.contains("(OOC)"));
        assert!(test_system("A", "b", "become").contains("completely this character"));
    }

    #[test]
    fn a_worn_transform_changes_the_prompt_card_only_and_the_target_is_found_by_name() {
        let mut c = dorms_core::CharacterData::default();
        c.description = "A shy student.".into(); c.personality = "quiet".into();
        let t = db::ChatTransform { character_id: "a".into(), name: "Pirate".into(), description: "Loud.".into(), mode: "blend".into(), transform_id: String::new() };
        let mut b = c.clone(); apply(&mut b, &t);
        assert!(b.description.starts_with("A shy student.") && b.description.contains("transformed into: Pirate. Loud.") && b.personality == "quiet");
        let mut m = c.clone(); apply(&mut m, &db::ChatTransform { mode: "become".into(), ..t.clone() });
        assert!(!m.description.contains("shy") && m.description.contains("Pirate") && m.personality.is_empty());
        let members = vec![("1".to_string(), "Mira".to_string()), ("2".to_string(), "Mira Jones".to_string())];
        assert_eq!(split_target("Mira Jones a tiny dragon", &members), Some(("2".into(), "a tiny dragon")));
        assert_eq!(split_target("mira: off", &members), Some(("1".into(), "off")));
        assert_eq!(split_target("Miranda off", &members), None);
        assert_eq!(split_target("a tiny dragon", &[("1".to_string(), "Mira".to_string())]), Some(("1".into(), "a tiny dragon")));
        assert!(is_revert("Off.") && is_revert(" back ") && !is_revert("a dragon"));
    }
}
