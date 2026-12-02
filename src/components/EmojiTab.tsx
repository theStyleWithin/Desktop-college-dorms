import { useEffect, useMemo, useRef, useState } from "react";
import { api, emojiUrl, type EmojiFolder, type EmojiItem } from "../api";
import { reloadEmoji, useEmoji, useEmojiFolders } from "../lib/emoji";
import { pathName } from "../lib/rooms";
import { errText } from "../lib/util";
import { useStore } from "../store";
import { useToast } from "./ui";
import PictureLinkBox from "./PictureLinkBox";
import EmojiGG from "./EmojiGG";

const MAX = { emoji: 500, sticker: 300 };
/** How many emoji and stickers the characters are told about at most (the same numbers as the app uses when it writes their prompt). */
const TOLD = { emoji: 60, sticker: 24 };
const SIZES = [56, 80, 112];

/**
 * Settings → Customization → Emoji & stickers: your library of emoji and stickers. A grid you can drag to put in your own order, folders (and folders inside folders)
 * you can drag things into, tags to find them again, and a way to choose which ones the characters know about (each one costs space in their prompt).
 */
export default function EmojiTab() {
  const { rooms } = useStore();
  const all = useEmoji();
  const folders = useEmojiFolders();
  const toast = useToast();
  const [here, setHere] = useState<string | null>(null);            // the folder that is open (null: the top)
  const [q, setQ] = useState(""), [kindF, setKindF] = useState<"all" | "emoji" | "sticker">("all"), [tagF, setTagF] = useState<string[]>([]);
  const [size, setSize] = useState(() => { try { return Number(localStorage.getItem("dorms.emoji.size")) || 80; } catch { return 80; } });
  const [sel, setSel] = useState<string[]>([]), [anchor, setAnchor] = useState<string | null>(null);
  const [scope, setScope] = useState<string>("");                    // where new ones work: "" = everywhere, else a room id
  const [addKind, setAddKind] = useState<"emoji" | "sticker">("emoji");
  const [busy, setBusy] = useState(false), [gg, setGg] = useState(false);
  const drag = useRef<{ ids: string[] } | { folder: string } | null>(null);
  const [over, setOver] = useState<string | null>(null);
  const fileInput = useRef<HTMLInputElement>(null);

  const byId = useMemo(() => new Map(folders.map((f) => [f.id, f])), [folders]);
  // when the open folder is taken away, go back to the top
  useEffect(() => { if (here && !byId.has(here)) setHere(null); }, [here, byId]);
  const count = (k: "emoji" | "sticker") => all.filter((i) => i.kind === k).length;
  const filtering = !!q.trim() || kindF !== "all" || tagF.length > 0;
  const allTags = useMemo(() => { const m = new Map<string, number>(); all.forEach((i) => (i.tags ?? []).forEach((t) => m.set(t, (m.get(t) ?? 0) + 1))); return [...m.entries()].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0])).slice(0, 24); }, [all]);

  const matches = (i: EmojiItem) => (kindF === "all" || i.kind === kindF)
    && (!q.trim() || `${i.name} ${i.meaning} ${(i.tags ?? []).join(" ")}`.toLowerCase().includes(q.trim().toLowerCase()))
    && tagF.every((t) => (i.tags ?? []).includes(t));
  // what the grid shows: while searching, everything that matches (from every folder); otherwise what is directly in the open folder
  const shown = useMemo(() => (filtering ? all.filter(matches) : all.filter((i) => (i.folder_id ?? null) === here)),
    [all, filtering, here, q, kindF, tagF]);   // eslint-disable-line react-hooks/exhaustive-deps
  const subfolders = filtering ? [] : folders.filter((f) => (f.parent_id ?? null) === here);
  const trail: EmojiFolder[] = []; for (let f = here ? byId.get(here) : undefined, n = 0; f && n < 50; f = f.parent_id ? byId.get(f.parent_id) : undefined, n++) trail.unshift(f);

  const run = async (fn: () => Promise<unknown>) => { try { await fn(); await reloadEmoji(); } catch (e) { toast(errText(e), "err"); } };
  const pathOf = (id: string | null | undefined) => { const out: string[] = []; for (let f = id ? byId.get(id) : undefined, n = 0; f && n < 50; f = f.parent_id ? byId.get(f.parent_id) : undefined, n++) out.unshift(f.name); return out.join(" › "); };

  const add = async (files: FileList | File[] | null, extra: { credit?: string } = {}) => {
    if (!files?.length) return;
    setBusy(true);
    let made = 0;
    for (const f of Array.from(files)) {
      try { await api.addEmoji(f, addKind, "", "", scope ? Number(scope) : null, { folderId: here, ...extra }); made++; } catch (e) { toast(`${f.name}: ${errText(e)}`, "err"); }
    }
    await reloadEmoji(); setBusy(false);
    if (made) toast(`Added ${made} ${addKind === "emoji" ? "emoji" : made === 1 ? "sticker" : "stickers"}${here ? ` to "${byId.get(here)?.name}"` : ""}.`, "ok");
  };

  // ---- selecting
  const pick = (id: string, e: React.MouseEvent) => {
    const ids = shown.map((i) => i.id);
    if (e.shiftKey && anchor && ids.includes(anchor)) {
      const a = ids.indexOf(anchor), b = ids.indexOf(id);
      setSel(ids.slice(Math.min(a, b), Math.max(a, b) + 1));
    } else if (e.ctrlKey || e.metaKey) { setSel((s) => (s.includes(id) ? s.filter((x) => x !== id) : [...s, id])); setAnchor(id); }
    else { setSel([id]); setAnchor(id); }
  };
  const chosen = sel.map((id) => all.find((i) => i.id === id)).filter((i): i is EmojiItem => !!i);

  // ---- dragging: a tile to a new place in the grid, or into a folder (a folder card, or a step of the path above); a folder card into another folder
  const startDragTile = (id: string) => (e: React.DragEvent) => {
    drag.current = { ids: sel.includes(id) ? sel : [id] };
    e.dataTransfer.effectAllowed = "move"; e.dataTransfer.setData("text/plain", id);
  };
  const dropOnTile = (targetId: string) => (e: React.DragEvent) => {
    e.preventDefault(); setOver(null);
    const d = drag.current; drag.current = null;
    if (!d || !("ids" in d) || filtering) return;
    const ids = shown.map((i) => i.id);
    const moving = d.ids.filter((x) => ids.includes(x) && x !== targetId);
    if (!moving.length || !ids.includes(targetId)) return;
    const rest = ids.filter((x) => !moving.includes(x));
    const at = rest.indexOf(targetId) + (ids.indexOf(moving[0]) < ids.indexOf(targetId) ? 1 : 0);
    rest.splice(at, 0, ...moving);
    void run(() => api.reorderEmoji(rest));
  };
  const dropOnFolder = (folderId: string | null) => (e: React.DragEvent) => {
    e.preventDefault(); e.stopPropagation(); setOver(null);
    const d = drag.current; drag.current = null;
    if (!d) return;
    if ("ids" in d) { void run(async () => { await api.moveEmoji(d.ids, folderId); setSel([]); }); }
    else if (d.folder !== folderId) { const f = byId.get(d.folder); if (f) void run(() => api.updateEmojiFolder(f.id, f.name, folderId)); }
  };
  const allowDrop = (key: string) => (e: React.DragEvent) => { if (drag.current) { e.preventDefault(); if (over !== key) setOver(key); } };

  const newFolder = async () => {
    const name = window.prompt(here ? `New folder inside "${byId.get(here)?.name}":` : "New folder:");
    if (name && name.trim()) await run(() => api.createEmojiFolder(name, here));
  };
  const renameFolder = async (f: EmojiFolder) => {
    const name = window.prompt("Folder name:", f.name);
    if (name && name.trim() && name !== f.name) await run(() => api.updateEmojiFolder(f.id, name, f.parent_id));
  };
  const deleteFolder = async (f: EmojiFolder) => {
    const inside = all.filter((i) => i.folder_id === f.id).length, subs = folders.filter((x) => x.parent_id === f.id).length;
    if (!window.confirm(`Take the folder "${f.name}" away? ${inside || subs ? "What is inside it (" + [inside ? `${inside} item${inside === 1 ? "" : "s"}` : "", subs ? `${subs} folder${subs === 1 ? "" : "s"}` : ""].filter(Boolean).join(" and ") + ") moves up one level. " : ""}Nothing is deleted.`)) return;
    await run(() => api.deleteEmojiFolder(f.id));
  };
  const moveFolder = (f: EmojiFolder, dir: -1 | 1) => {
    const sibs = folders.filter((x) => (x.parent_id ?? null) === (f.parent_id ?? null)).map((x) => x.id);
    const i = sibs.indexOf(f.id), j = i + dir;
    if (j < 0 || j >= sibs.length) return;
    [sibs[i], sibs[j]] = [sibs[j], sibs[i]];
    void run(() => api.reorderEmojiFolders(sibs));
  };

  const told = (k: "emoji" | "sticker") => Math.min(TOLD[k], all.filter((i) => i.kind === k && !i.ai_hidden).length);

  return (
    <div className="emoji-tab emoji-lib" data-testid="emoji-tab">
      <h3>Emoji &amp; stickers</h3>
      <p className="sub">Your own pictures for chat. Type an <b>emoji</b> as <code>:name:</code> or pick it beside the message box; a <b>sticker</b> is a bigger picture you send as a whole message. Put them in folders, give them tags, and drag them into the order you like.</p>
      <div className="emoji-count" data-testid="emoji-count">
        <b>{count("emoji")}</b> of {MAX.emoji} emoji · <b>{count("sticker")}</b> of {MAX.sticker} stickers · characters know about <b data-testid="emoji-told">{told("emoji")}</b> emoji and <b>{told("sticker")}</b> stickers
        <small className="muted"> (they are told up to {TOLD.emoji} emoji and {TOLD.sticker} stickers, in your order; hide the rest from them in a picture's details)</small>
      </div>

      <div className="emoji-bar">
        <input type="search" value={q} placeholder="Search names, meanings and tags…" aria-label="Search emoji and stickers" data-testid="emoji-search" onChange={(e) => setQ(e.target.value)} style={{ maxWidth: 300 }} />
        <select value={kindF} aria-label="Show" data-testid="emoji-kind" onChange={(e) => setKindF(e.target.value as typeof kindF)}>
          <option value="all">Emoji and stickers</option><option value="emoji">Emoji only</option><option value="sticker">Stickers only</option>
        </select>
        <label className="emoji-size">Size <input type="range" min={0} max={2} step={1} value={Math.max(0, SIZES.indexOf(size))} aria-label="Picture size" data-testid="emoji-size" onChange={(e) => { const v = SIZES[Number(e.target.value)]; setSize(v); try { localStorage.setItem("dorms.emoji.size", String(v)); } catch { /* not remembered */ } }} /></label>
      </div>
      {allTags.length > 0 && (
        <div className="chips emoji-tags" data-testid="emoji-tag-filter" aria-label="Filter by tag">
          {allTags.map(([t, n]) => <button key={t} type="button" className={`chip${tagF.includes(t) ? " on" : ""}`} aria-pressed={tagF.includes(t)} data-tag={t} onClick={() => setTagF((a) => (a.includes(t) ? a.filter((x) => x !== t) : [...a, t]))}>#{t} <small>{n}</small></button>)}
          {tagF.length > 0 && <button type="button" className="chip" onClick={() => setTagF([])}>Clear tags</button>}
        </div>
      )}

      <div className="emoji-add card" data-testid="emoji-add-box">
        <div className="row" style={{ gap: 8, flexWrap: "wrap", alignItems: "end" }}>
          <label className="field" style={{ margin: 0 }}><span>Add as</span>
            <select value={addKind} aria-label="Add as" data-testid="emoji-add-kind" onChange={(e) => setAddKind(e.target.value as typeof addKind)}><option value="emoji">Emoji</option><option value="sticker">Sticker</option></select></label>
          <label className="field" style={{ margin: 0, minWidth: 200 }}><span>New ones work in</span>
            <select value={scope} onChange={(e) => setScope(e.target.value)} aria-label="Where new ones work" data-testid="emoji-scope">
              <option value="">Everywhere</option>
              {rooms.map((r) => <option key={r.id} value={r.id}>{pathName(rooms, r.id)}</option>)}
            </select></label>
          <button className="btn primary" disabled={busy || count(addKind) >= MAX[addKind]} data-testid="emoji-add" onClick={() => fileInput.current?.click()}>＋ Add files…</button>
          <button className="btn" data-testid="emoji-gg-open" title="Look through emoji.gg and save what you like" onClick={() => setGg(true)}>🌐 Browse emoji.gg…</button>
          <input ref={fileInput} type="file" accept="image/png,image/jpeg,image/webp,image/gif" multiple hidden data-testid="emoji-file" onChange={(e) => { void add(e.target.files); e.target.value = ""; }} />
        </div>
        <PictureLinkBox testid="emoji-link" busy={busy || count(addKind) >= MAX[addKind]} placeholder="…or copy one from a picture link (https://…)" onFile={async (f) => { await add([f]); }} />
        <small className="muted">Any size of PNG, JPG, WebP or GIF is shrunk to fit and made into {addKind === "emoji" ? "an emoji" : "a sticker"} (animated GIFs stay animated). New ones go in {here ? <>the folder <b>{byId.get(here)?.name}</b></> : "the top of the library"}; the file name becomes the name.</small>
      </div>

      <div className="emoji-crumbs" data-testid="emoji-crumbs">
        <button type="button" className={`crumb${over === "top" ? " over" : ""}`} data-crumb="top" onClick={() => { setHere(null); setSel([]); }} onDragOver={allowDrop("top")} onDragLeave={() => setOver(null)} onDrop={dropOnFolder(null)}>🏠 Library</button>
        {trail.map((f) => (
          <span key={f.id} className="row" style={{ gap: 4 }}>
            <span aria-hidden>›</span>
            <button type="button" className={`crumb${over === "c" + f.id ? " over" : ""}`} data-crumb={f.id} onClick={() => { setHere(f.id); setSel([]); }} onDragOver={allowDrop("c" + f.id)} onDragLeave={() => setOver(null)} onDrop={dropOnFolder(f.id)}>📁 {f.name}</button>
          </span>
        ))}
        {!filtering && <button type="button" className="btn sm" style={{ marginLeft: "auto" }} data-testid="emoji-folder-new" onClick={() => void newFolder()}>＋ New folder</button>}
        {filtering && <span className="hint" style={{ marginLeft: "auto" }}>Showing matches from every folder. Clear the search to arrange.</span>}
      </div>

      {chosen.length > 0 && <BulkBar chosen={chosen} folders={folders} pathOf={pathOf} onDone={() => setSel([])} run={run} />}

      <div className="emoji-grid-wrap" data-testid="emoji-grid-wrap">
        {subfolders.length > 0 && (
          <div className="emoji-folders" data-testid="emoji-folders">
            {subfolders.map((f, i) => {
              const n = all.filter((x) => x.folder_id === f.id).length, m = folders.filter((x) => x.parent_id === f.id).length;
              return (
                <div key={f.id} className={`emoji-folder${over === f.id ? " over" : ""}`} data-folder-id={f.id} data-folder-name={f.name} draggable
                  onDragStart={(e) => { drag.current = { folder: f.id }; e.dataTransfer.effectAllowed = "move"; e.dataTransfer.setData("text/plain", f.id); }}
                  onDragOver={allowDrop(f.id)} onDragLeave={() => setOver(null)} onDrop={dropOnFolder(f.id)}>
                  <button type="button" className="emoji-folder-open" data-testid="emoji-folder-open" onClick={() => { setHere(f.id); setSel([]); }}>
                    <span className="emoji-folder-icon" aria-hidden>📁</span><b>{f.name}</b><small>{n} item{n === 1 ? "" : "s"}{m ? ` · ${m} folder${m === 1 ? "" : "s"}` : ""}</small>
                  </button>
                  <span className="emoji-folder-tools">
                    <button type="button" className="iconbtn" aria-label={`Move ${f.name} earlier`} data-testid="folder-earlier" disabled={i === 0} onClick={() => moveFolder(f, -1)}>◀</button>
                    <button type="button" className="iconbtn" aria-label={`Move ${f.name} later`} data-testid="folder-later" disabled={i === subfolders.length - 1} onClick={() => moveFolder(f, 1)}>▶</button>
                    <button type="button" className="iconbtn" aria-label={`Rename ${f.name}`} data-testid="folder-rename" onClick={() => void renameFolder(f)}>✎</button>
                    <button type="button" className="iconbtn" aria-label={`Take ${f.name} away`} data-testid="folder-delete" onClick={() => void deleteFolder(f)}>🗑</button>
                  </span>
                </div>
              );
            })}
          </div>
        )}
        {shown.length === 0 ? (
          <p className="hint" data-testid="emoji-empty">{filtering ? "Nothing matches." : subfolders.length ? "No pictures directly in this folder." : here ? "This folder is empty. Add files, or drag pictures here." : "Nothing here yet. Add some files above."}</p>
        ) : (
          <div className="emoji-grid" data-testid="emoji-grid" style={{ ["--emoji-tile" as string]: `${size}px` }}>
            {shown.map((i) => (
              <button key={i.id} type="button" className={`emoji-tile${sel.includes(i.id) ? " on" : ""}${over === "t" + i.id ? " over" : ""}${i.ai_hidden ? " quiet" : ""}`} data-emoji-tile={i.name} data-kind={i.kind} data-id={i.id}
                title={`${i.kind === "emoji" ? ":" + i.name + ":" : "[sticker: " + i.name + "]"}${i.meaning ? " · " + i.meaning : ""}${filtering && i.folder_id ? " · in " + pathOf(i.folder_id) : ""}`}
                draggable onDragStart={startDragTile(i.id)} onDragEnd={() => { drag.current = null; setOver(null); }}
                onDragOver={(e) => { if (drag.current && "ids" in drag.current && !filtering) { e.preventDefault(); if (over !== "t" + i.id) setOver("t" + i.id); } }}
                onDragLeave={() => setOver(null)} onDrop={dropOnTile(i.id)} onClick={(e) => pick(i.id, e)}>
                <img src={emojiUrl(i)} alt={i.name} draggable={false} />
                <span className="emoji-tile-name">{i.name}</span>
                {i.ai_hidden ? <span className="emoji-tile-badge" title="Hidden from the characters">🙈</span> : null}
              </button>
            ))}
          </div>
        )}
      </div>
      {gg && <EmojiGG folderId={here} folderName={here ? byId.get(here)?.name : undefined} roomId={scope ? Number(scope) : null} onClose={() => setGg(false)} />}
      {chosen.length === 1 && <Detail key={chosen[0].id} it={chosen[0]} folders={folders} pathOf={pathOf} run={run} onGone={() => setSel([])} />}
      {chosen.length === 0 && shown.length > 0 && <div className="hint">Click a picture to edit it; Ctrl/Shift-click selects several. {filtering ? "" : "Drag pictures to put them in order, or onto a folder (or a step of the path above) to file them."}</div>}
    </div>
  );
}

/** What can be done to every selected picture at once. */
function BulkBar({ chosen, folders, pathOf, onDone, run }: { chosen: EmojiItem[]; folders: EmojiFolder[]; pathOf: (id: string | null | undefined) => string; onDone: () => void; run: (fn: () => Promise<unknown>) => Promise<void> }) {
  const [tag, setTag] = useState("");
  const ids = chosen.map((i) => i.id);
  return (
    <div className="emoji-bulk card row" data-testid="emoji-bulk" style={{ gap: 8, flexWrap: "wrap", alignItems: "center" }}>
      <b>{chosen.length} selected</b>
      <select aria-label="Move the selected into a folder" data-testid="bulk-move" value="" onChange={(e) => { const v = e.target.value; if (v === "") return; void run(async () => { await api.moveEmoji(ids, v === "__top" ? null : v); onDone(); }); }}>
        <option value="">Move to…</option>
        <option value="__top">🏠 Library (no folder)</option>
        {folders.map((f) => <option key={f.id} value={f.id}>📁 {pathOf(f.id)}</option>)}
      </select>
      <input type="text" value={tag} placeholder="Add a tag…" aria-label="Tag to add" data-testid="bulk-tag-input" maxLength={24} style={{ width: 130 }} onChange={(e) => setTag(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter") (e.currentTarget.nextElementSibling as HTMLButtonElement | null)?.click(); }} />
      <button type="button" className="btn sm" data-testid="bulk-tag-add" disabled={!tag.trim()} onClick={() => { const t = tag; setTag(""); void run(async () => { for (const i of chosen) await api.updateEmoji(i.id, i.name, i.meaning, i.room_id, { tags: [...(i.tags ?? []), t] }); }); }}>Tag them</button>
      <button type="button" className="btn sm" data-testid="bulk-hide" onClick={() => void run(async () => { const hide = chosen.some((i) => !i.ai_hidden); for (const i of chosen) await api.updateEmoji(i.id, i.name, i.meaning, i.room_id, { aiHidden: hide }); })}>{chosen.some((i) => !i.ai_hidden) ? "Hide from characters" : "Let characters know them"}</button>
      <button type="button" className="btn sm danger" data-testid="bulk-delete" onClick={() => { if (window.confirm(`Delete ${chosen.length} picture${chosen.length === 1 ? "" : "s"}? This can't be undone.`)) void run(async () => { for (const i of chosen) await api.deleteEmoji(i.id); onDone(); }); }}>Delete</button>
      <button type="button" className="btn ghost sm" onClick={onDone}>Clear selection</button>
    </div>
  );
}

/** One picture's details: name, meaning, tags, where it works, whether the characters know it, and its folder. Saved as each field is left. */
function Detail({ it, folders, pathOf, run, onGone }: { it: EmojiItem; folders: EmojiFolder[]; pathOf: (id: string | null | undefined) => string; run: (fn: () => Promise<unknown>) => Promise<void>; onGone: () => void }) {
  const { rooms } = useStore();
  const toast = useToast();
  const [name, setName] = useState(it.name), [meaning, setMeaning] = useState(it.meaning), [tag, setTag] = useState("");
  const save = async (patch: { name?: string; meaning?: string; room?: number | null; tags?: string[]; aiHidden?: boolean }) => {
    try { await api.updateEmoji(it.id, patch.name ?? name, patch.meaning ?? meaning, patch.room === undefined ? it.room_id : patch.room, { tags: patch.tags, aiHidden: patch.aiHidden }); await reloadEmoji(); }
    catch (e) { toast(errText(e), "err"); setName(it.name); setMeaning(it.meaning); }
  };
  const tags = it.tags ?? [];
  const addTag = () => { const t = tag.trim(); setTag(""); if (t) void save({ tags: [...tags, t] }); };
  return (
    <div className="emoji-detail card" data-testid="emoji-detail" data-emoji-row={it.name} data-kind={it.kind}>
      <img className={it.kind === "emoji" ? "emoji big" : "sticker prev"} src={emojiUrl(it)} alt={it.name} />
      <div className="emoji-fields">
        <label><span>Name</span><input value={name} maxLength={24} aria-label="Name" data-testid="detail-name" onChange={(e) => setName(e.target.value)} onBlur={() => name !== it.name && void save({ name })} onKeyDown={(e) => e.key === "Enter" && (e.target as HTMLInputElement).blur()} /></label>
        <label><span>Meaning (so characters know when to use it)</span><input value={meaning} maxLength={80} placeholder="e.g. celebrating, or a shy wave" aria-label="Meaning" data-testid="detail-meaning" onChange={(e) => setMeaning(e.target.value)} onBlur={() => meaning !== it.meaning && void save({ meaning })} onKeyDown={(e) => e.key === "Enter" && (e.target as HTMLInputElement).blur()} /></label>
        <div className="field"><span>Tags</span>
          <div className="chips" data-testid="detail-tags">
            {tags.map((t) => <span key={t} className="chip on" data-tag={t}>#{t} <button type="button" className="iconbtn" aria-label={`Remove the tag ${t}`} onClick={() => void save({ tags: tags.filter((x) => x !== t) })}>×</button></span>)}
            <input value={tag} placeholder="Add a tag, press Enter" aria-label="Add a tag" data-testid="detail-tag-input" maxLength={24} style={{ width: 170 }} onChange={(e) => setTag(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter" || e.key === ",") { e.preventDefault(); addTag(); } }} onBlur={addTag} />
          </div>
        </div>
        <label><span>Works in</span>
          <select value={it.room_id ?? ""} aria-label="Works in" data-testid="detail-room" onChange={(e) => void save({ room: e.target.value ? Number(e.target.value) : null })}>
            <option value="">Everywhere</option>
            {rooms.map((r) => <option key={r.id} value={r.id}>{pathName(rooms, r.id)}</option>)}
          </select></label>
        <label><span>Folder</span>
          <select value={it.folder_id ?? ""} aria-label="Folder" data-testid="detail-folder" onChange={(e) => void run(() => api.moveEmoji([it.id], e.target.value || null))}>
            <option value="">🏠 Library (no folder)</option>
            {folders.map((f) => <option key={f.id} value={f.id}>📁 {pathOf(f.id)}</option>)}
          </select></label>
        <label className="check" style={{ display: "flex", gap: 8, alignItems: "center" }}><input type="checkbox" checked={!it.ai_hidden} data-testid="detail-ai" onChange={(e) => void save({ aiHidden: !e.target.checked })} /> Characters know about this one <small className="muted">(each costs a little space in their prompt)</small></label>
        {it.credit ? <div className="hint" data-testid="detail-credit">{it.credit}</div> : null}
      </div>
      <div className="emoji-use"><code>{it.kind === "emoji" ? `:${it.name}:` : `[sticker: ${it.name}]`}</code>
        <button className="btn danger sm" data-testid="detail-delete" aria-label={`Delete ${it.name}`} onClick={async () => { if (!window.confirm(`Delete "${it.name}"?`)) return; try { await api.deleteEmoji(it.id); await reloadEmoji(); onGone(); } catch (e) { toast(errText(e), "err"); } }}>Delete</button>
      </div>
    </div>
  );
}
