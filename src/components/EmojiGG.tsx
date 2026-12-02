import { useEffect, useRef, useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { api, type GgItem, type GgSearch } from "../api";
import { reloadEmoji } from "../lib/emoji";
import { errText } from "../lib/util";
import { sget, sset } from "../lib/scoped";
import { Modal, useToast } from "./ui";

/**
 * Browse emoji.gg and save what you like into your library. The list is fetched from emoji.gg only when this window opens (and kept on this device for a
 * day), previews and saves go through the app, and each picture shows who made it. A picture is saved as an emoji or a sticker only when you press Save.
 */
const queue: (() => void)[] = []; let running = 0;
const slot = () => new Promise<void>((ok) => { const go = () => { running++; ok(); }; if (running < 4) go(); else queue.push(go); });
const free = () => { running--; queue.shift()?.(); };
const seen = new Map<number, string>();

function Thumb({ it }: { it: GgItem }) {
  const ref = useRef<HTMLSpanElement>(null);
  const [src, setSrc] = useState<string | null>(seen.get(it.id) ?? null), [bad, setBad] = useState(false);
  useEffect(() => {
    if (src || bad) return;
    const el = ref.current; if (!el) return;
    let dead = false;
    const io = new IntersectionObserver((es) => {
      if (!es.some((e) => e.isIntersecting)) return;
      io.disconnect();
      void (async () => {
        await slot();
        try { const p = await api.emojiggThumb(it.id); const u = convertFileSrc(p); seen.set(it.id, u); if (!dead) setSrc(u); }
        catch { if (!dead) setBad(true); } finally { free(); }
      })();
    }, { rootMargin: "200px" });
    io.observe(el);
    return () => { dead = true; io.disconnect(); };
  }, [src, bad, it.id]);
  return <span ref={ref} className="gg-thumb">{src ? <img src={src} alt={it.title} draggable={false} /> : <span className="muted">{bad ? "?" : "…"}</span>}</span>;
}

export default function EmojiGG({ folderId, folderName, roomId, onClose }: { folderId: string | null; folderName?: string; roomId: number | null; onClose: () => void }) {
  const toast = useToast();
  const [query, setQuery] = useState(""), [q, setQ] = useState("");
  const [category, setCategory] = useState<number | null>(null), [animated, setAnimated] = useState<boolean | null>(null), [sort, setSort] = useState("popular");
  const [adult, setAdult] = useState(() => sget("dorms.emojigg.adult") === "1");
  const [page, setPage] = useState(0), [data, setData] = useState<GgSearch | null>(null), [err, setErr] = useState(""), [loading, setLoading] = useState(true);
  const [pickId, setPickId] = useState<number | null>(null), [busy, setBusy] = useState(false);
  const refresh = useRef(false), [tick, setTick] = useState(0);
  useEffect(() => { const t = window.setTimeout(() => { setQ(query); setPage(0); }, 300); return () => window.clearTimeout(t); }, [query]);
  useEffect(() => {
    let dead = false;
    setLoading(true); setErr("");
    api.emojiggSearch({ query: q, category, animated, adult, sort, page, refresh: refresh.current }).then((r) => { if (!dead) { setData(r); setLoading(false); } })
      .catch((e) => { if (!dead) { setErr(errText(e)); setLoading(false); } });
    refresh.current = false;
    return () => { dead = true; };
  }, [q, category, animated, adult, sort, page, tick]);   // eslint-disable-line react-hooks/exhaustive-deps
  const pick = data?.items.find((i) => i.id === pickId) ?? null;

  const save = async (it: GgItem, kind: "emoji" | "sticker") => {
    setBusy(true);
    try {
      const saved = await api.emojiggSave(it.id, kind, folderId, roomId);
      await reloadEmoji();
      setData((d) => (d ? { ...d, items: d.items.map((x) => (x.id === it.id ? { ...x, saved: true } : x)) } : d));
      toast(`Saved "${saved.name}" as ${kind === "emoji" ? "an emoji" : "a sticker"}${folderId ? ` in "${folderName ?? "the folder"}"` : ""}.`, "ok");
    } catch (e) { toast(errText(e), "err"); } finally { setBusy(false); }
  };
  const fresh = data && data.fetched_at ? new Date(data.fetched_at).toLocaleString() : "an older copy (emoji.gg couldn't be reached)";

  return (
    <Modal title="🌐 Browse emoji.gg" onClose={onClose} wide>
      <div className="gg" data-testid="emojigg">
        <p className="hint" style={{ margin: 0 }} data-testid="gg-notice">These pictures come from <b>emoji.gg</b> and were made by its community: they belong to their creators, so check emoji.gg's terms before using them anywhere public. The list is fetched when you open this window and kept on this device for a day; nothing about you is sent. {data ? <>List fetched {fresh}. </> : null}<button type="button" className="link" data-testid="gg-refresh" onClick={() => { refresh.current = true; setPage(0); setTick((t) => t + 1); }}>Fetch it again</button></p>
        <div className="emoji-bar">
          <input type="search" value={query} placeholder="Search emoji.gg…" aria-label="Search emoji.gg" data-testid="gg-search" autoFocus onChange={(e) => setQuery(e.target.value)} style={{ maxWidth: 260 }} />
          <select value={category ?? ""} aria-label="Category" data-testid="gg-category" onChange={(e) => { setCategory(e.target.value ? Number(e.target.value) : null); setPage(0); }}>
            <option value="">All categories</option>
            {(data?.categories ?? []).map((c) => <option key={c.id} value={c.id}>{c.name} ({c.count})</option>)}
          </select>
          <select value={animated === null ? "" : animated ? "yes" : "no"} aria-label="Animated" data-testid="gg-animated" onChange={(e) => { setAnimated(e.target.value === "" ? null : e.target.value === "yes"); setPage(0); }}>
            <option value="">Still and animated</option><option value="no">Still only</option><option value="yes">Animated only</option>
          </select>
          <select value={sort} aria-label="Order" data-testid="gg-sort" onChange={(e) => { setSort(e.target.value); setPage(0); }}>
            <option value="popular">Most liked</option><option value="new">Newest</option><option value="name">By name</option>
          </select>
          <label className="check" style={{ display: "flex", gap: 6, alignItems: "center" }}><input type="checkbox" checked={adult} data-testid="gg-adult" onChange={(e) => { if (e.target.checked && !window.confirm("Show adult (18+) pictures too?")) return; setAdult(e.target.checked); try { sset("dorms.emojigg.adult", e.target.checked ? "1" : "0"); } catch { /* not remembered */ } setPage(0); }} /> Show adult (18+)</label>
        </div>
        {err ? <div className="banner" role="alert" data-testid="gg-error">{err}</div> : null}
        {loading && !data ? <p className="hint">Fetching emoji.gg's list…</p> : null}
        {data && (
          <>
            <div className="hint" data-testid="gg-count">{data.total.toLocaleString()} picture{data.total === 1 ? "" : "s"}{loading ? " · looking…" : ""} · page {data.page + 1} of {data.pages}</div>
            <div className="gg-grid" data-testid="gg-grid">
              {data.items.map((it) => (
                <button key={it.id} type="button" className={`gg-tile${pickId === it.id ? " on" : ""}${it.saved ? " saved" : ""}`} data-gg-id={it.id} data-gg-title={it.title} title={`${it.title} · by ${it.by || "someone"}`}
                  onClick={() => setPickId(it.id)} onDoubleClick={() => { if (!busy) void save(it, "emoji"); }}>
                  <Thumb it={it} /><span className="gg-name">{it.title}</span>{it.saved ? <span className="gg-saved" title="Already in your library">✓</span> : null}
                </button>
              ))}
            </div>
            {data.items.length === 0 && !loading ? <p className="hint">Nothing matches.</p> : null}
            <div className="row" style={{ gap: 8, justifyContent: "center" }}>
              <button className="btn sm" disabled={page <= 0 || loading} data-testid="gg-prev" onClick={() => setPage((p) => Math.max(0, p - 1))}>‹ Previous</button>
              <button className="btn sm" disabled={page >= data.pages - 1 || loading} data-testid="gg-next" onClick={() => setPage((p) => p + 1)}>Next ›</button>
            </div>
          </>
        )}
        {pick ? (
          <div className="gg-pick card row" data-testid="gg-pick" style={{ gap: 12, alignItems: "center", flexWrap: "wrap" }}>
            <div className="grow"><b>{pick.title}</b><br /><small className="muted">by {pick.by || "someone"} · {pick.animated ? "animated" : "still"} · {pick.faves} likes · emoji.gg/emoji/{pick.slug}</small>{pick.saved ? <><br /><small>✓ Already in your library</small></> : null}</div>
            <button className="btn primary" disabled={busy} data-testid="gg-save-emoji" onClick={() => void save(pick, "emoji")}>Save as emoji</button>
            <button className="btn" disabled={busy} data-testid="gg-save-sticker" onClick={() => void save(pick, "sticker")}>Save as sticker</button>
          </div>
        ) : data && data.items.length > 0 ? <div className="hint">Click a picture to see who made it and save it (double-click saves it as an emoji straight away). It goes {folderId ? <>in the folder <b>{folderName}</b></> : "in the top of your library"}.</div> : null}
      </div>
    </Modal>
  );
}
