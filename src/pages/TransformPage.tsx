import { useCallback, useEffect, useRef, useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { api, type Transform } from "../api";
import PictureLinkBox from "../components/PictureLinkBox";
import { useToast } from "../components/ui";
import { errText, tokens } from "../lib/util";

/**
 * Transform: a library of lightweight changes any character can put on in a chat, without making a new character. Make one here, then try it out on Tokenator
 * (it plays the Transform in a small chat, as the test subject) before using it on a real character with /transform in a chat.
 */
const EXAMPLES: [string, string][] = [
  ["Pirate Captain", "A swaggering pirate captain with a booming laugh, a salt-stained coat and a parrot on one shoulder. Speaks in sea slang, loves rum and treasure, and is fiercely loyal to their crew."],
  ["Tiny Dragon", "A tiny dragon no bigger than a cat, with shimmering scales and a habit of puffing little sparks when excited. Proud, curious and a bit greedy about shiny things; speaks in short, cheeky sentences."],
  ["Noir Detective", "A weary 1940s detective in a rain-soaked trench coat. Narrates in dry, poetic one-liners, trusts nobody, and always notices the small detail everyone else missed."],
  ["Medieval Knight", "A noble medieval knight in shining armour who speaks formally and swears oaths easily. Brave to a fault, courteous to everyone, and terribly serious about honour."],
];
type Draft = { id: string; name: string; description: string; mode: "blend" | "become" };
type Msg = { role: "user" | "assistant"; text: string };
const blank = (): Draft => ({ id: "", name: "", description: "", mode: "blend" });

export default function TransformPage() {
  const toast = useToast();
  const [list, setList] = useState<Transform[] | null>(null);
  const [sel, setSel] = useState<string | "new">("new");
  const [d, setD] = useState<Draft>(blank());
  const [saved, setSaved] = useState<Draft>(blank());
  const [busy, setBusy] = useState(false);
  const [test, setTest] = useState<Msg[]>([]), [say, setSay] = useState(""), [thinking, setThinking] = useState(false), [terr, setTerr] = useState("");
  const log = useRef<HTMLDivElement>(null);
  const fileInput = useRef<HTMLInputElement>(null);

  const load = useCallback(async () => { try { const l = await api.listTransforms(); setList(l); return l; } catch (e) { toast(errText(e), "err"); return [] as Transform[]; } }, [toast]);
  const open = (t: Transform | null) => {
    const x: Draft = t ? { id: t.id, name: t.name, description: t.description, mode: t.mode } : blank();
    setSel(t ? t.id : "new"); setD(x); setSaved(x); setTest([]); setTerr(""); setSay("");
  };
  useEffect(() => { void load().then((l) => { if (l[0]) open(l[0]); }); /* eslint-disable-next-line */ }, []);
  useEffect(() => { log.current?.scrollTo({ top: log.current.scrollHeight }); }, [test.length, thinking]);

  const current = list?.find((t) => t.id === d.id) ?? null;
  const dirty = d.name !== saved.name || d.description !== saved.description || d.mode !== saved.mode;
  const set = (p: Partial<Draft>) => setD((x) => ({ ...x, ...p }));

  const save = async () => {
    setBusy(true);
    try {
      const t = await api.saveTransform(d);
      const l = await load();
      const x: Draft = { id: t.id, name: t.name, description: t.description, mode: t.mode };
      setSel(t.id); setD(x); setSaved(x);
      toast(`Saved "${t.name}".`, "ok");
      return l;
    } catch (e) { toast(errText(e), "err"); } finally { setBusy(false); }
  };
  const remove = async () => {
    if (!current || !window.confirm(`Delete the Transform "${current.name}"? Characters that are wearing it keep it until they change back.`)) return;
    try { await api.deleteTransform(current.id); const l = await load(); open(l[0] ?? null); } catch (e) { toast(errText(e), "err"); }
  };
  const picture = async (f: File) => {
    let id = d.id;
    try {
      if (!id) { const t = await api.saveTransform(d); id = t.id; setD((x) => ({ ...x, id })); setSaved({ ...d, id }); setSel(id); }
      await api.setTransformPicture(id, f); await load();
    } catch (e) { toast(errText(e), "err"); }
  };

  const ask = async () => {
    const t = say.trim();
    if (!t || thinking) return;
    const next: Msg[] = [...test, { role: "user", text: t }];
    setTest(next); setSay(""); setThinking(true); setTerr("");
    try { const r = await api.transformTest(d, next.map((m) => ({ role: m.role, text: m.text, attached: 0, images: [] }))); setTest([...next, { role: "assistant", text: r.reply }]); }
    catch (e) { setTerr(errText(e)); } finally { setThinking(false); }
  };

  const pic = current?.picture_path ? convertFileSrc(current.picture_path) : null;
  const canTest = d.description.trim().length > 0;
  return (
    <div className="page transform-page" data-testid="transform-page">
      <div className="page-head"><div>
        <h1>Transform</h1>
        <div className="sub">Change who a character is for a while, without making a new one. Make a Transform here, try it out on Tokenator, then put it on any character in a chat with <code>/transform</code>.</div>
      </div></div>
      <div className="transform-cols">
        <aside className="transform-list" data-testid="transform-list">
          <button className="btn primary" data-testid="transform-new" onClick={() => open(null)}>＋ New Transform</button>
          {list === null ? <p className="hint">Loading…</p> : list.length === 0 ? <p className="hint" data-testid="transform-empty">No Transforms yet. Start one on the right, or pick an example.</p> : (
            <div className="transform-items">
              {list.map((t) => (
                <button key={t.id} type="button" className={`transform-item${sel === t.id ? " on" : ""}`} data-transform={t.name} aria-pressed={sel === t.id} onClick={() => open(t)}>
                  {t.picture_path ? <img src={convertFileSrc(t.picture_path)} alt="" /> : <span className="transform-noimg" aria-hidden>🦋</span>}
                  <span><b>{t.name}</b><small>{t.mode === "become" ? "becomes someone else" : "stays themselves, with this on top"}</small></span>
                </button>
              ))}
            </div>
          )}
        </aside>

        <section className="transform-edit card" data-testid="transform-edit">
          <label className="field"><span>Name <small className="muted">(what they are called while transformed)</small></span>
            <input type="text" maxLength={40} value={d.name} placeholder="e.g. Pirate Captain" aria-label="Transform name" data-testid="transform-name" onChange={(e) => set({ name: e.target.value })} /></label>
          <div className="field"><span>Picture <small className="muted">(optional)</small></span>
            <div className="row" style={{ gap: 10, flexWrap: "wrap", alignItems: "center" }}>
              {pic ? <img className="transform-pic" src={pic} alt="" data-testid="transform-pic" /> : <span className="hint">None</span>}
              <button className="btn sm" data-testid="transform-pic-upload" onClick={() => fileInput.current?.click()}>Upload…</button>
              {pic && <button className="btn ghost sm" data-testid="transform-pic-remove" onClick={async () => { if (current) { try { await api.clearTransformPicture(current.id); await load(); } catch (e) { toast(errText(e), "err"); } } }}>Remove</button>}
              <input ref={fileInput} type="file" hidden accept="image/png,image/jpeg,image/webp,image/gif" aria-label="Upload a picture for the Transform" onChange={(e) => { const f = e.target.files?.[0]; e.target.value = ""; if (f) void picture(f); }} />
            </div>
            <PictureLinkBox testid="transform-link" placeholder="…or paste a picture link (https://…)" onFile={picture} />
          </div>
          <label className="field"><span>How it works</span>
            <select value={d.mode} aria-label="How the Transform works" data-testid="transform-mode" onChange={(e) => set({ mode: e.target.value as Draft["mode"] })}>
              <option value="blend">Stay themselves, with this added on top (they keep their memories and nature)</option>
              <option value="become">Become someone completely different (their own description is set aside, which also takes less room)</option>
            </select></label>
          <label className="field"><span>Who they become <small className="muted">(the Transform itself: looks, nature, how they talk)</small></span>
            <textarea rows={7} value={d.description} maxLength={4000} aria-label="Who they become" data-testid="transform-desc" placeholder="Describe the kind of character they turn into…" onChange={(e) => set({ description: e.target.value })} />
            <div className="hint">About {tokens(d.description).toLocaleString()} tokens of the prompt while a character wears it.</div></label>
          <div className="chips" data-testid="transform-examples" aria-label="Examples to start from">
            <span className="hint">Start from an example:</span>
            {EXAMPLES.map(([n, text]) => <button key={n} type="button" className="chip" data-example={n} onClick={() => { set({ name: d.name.trim() ? d.name : n, description: text }); }}>{n}</button>)}
          </div>
          <div className="row" style={{ gap: 8 }}>
            <button className="btn primary" disabled={busy || !d.name.trim() || !d.description.trim() || (!!d.id && !dirty)} data-testid="transform-save" onClick={() => void save()}>{d.id ? (dirty ? "Save changes" : "Saved") : "Save Transform"}</button>
            {current && <button className="btn danger" data-testid="transform-delete" onClick={() => void remove()}>Delete</button>}
          </div>
        </section>

        <section className="transform-test card" data-testid="transform-test">
          <h3 style={{ marginTop: 0 }}>🧪 Try it on Tokenator</h3>
          <p className="hint" style={{ marginTop: 0 }}>Tokenator is your test subject: it plays this Transform as it is written on the left (you don't have to save first), so you can see how your model reads it. Write (OOC) to talk to Tokenator itself.</p>
          <div className="transform-log" ref={log} data-testid="transform-log" aria-live="polite">
            {!test.length && <p className="hint">{canTest ? `Say hello to ${d.name.trim() || "the Transform"}…` : "Write who they become first, then test it."}</p>}
            {test.map((m, i) => <div key={i} className={`picchat-msg ${m.role}`} data-role={m.role}><b>{m.role === "user" ? "You" : d.name.trim() || "Tokenator"}</b><span>{m.text}</span></div>)}
            {thinking && <div className="picchat-msg assistant" data-testid="transform-thinking"><i>{d.name.trim() || "Tokenator"} is thinking…</i></div>}
          </div>
          {terr && <div className="banner" role="alert" data-testid="transform-test-error">{terr}</div>}
          <textarea rows={2} value={say} placeholder="Say something…" aria-label="Message to the Transform" data-testid="transform-say" disabled={!canTest}
            onChange={(e) => setSay(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); void ask(); } }} />
          <div className="row" style={{ gap: 8 }}>
            <button className="btn primary" disabled={!canTest || thinking || !say.trim()} data-testid="transform-send" onClick={() => void ask()}>Send</button>
            <button className="btn ghost sm" disabled={!test.length} data-testid="transform-reset" onClick={() => { setTest([]); setTerr(""); }}>Start over</button>
          </div>
        </section>
      </div>
    </div>
  );
}
