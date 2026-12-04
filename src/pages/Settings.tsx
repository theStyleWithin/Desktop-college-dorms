import { sdel } from "../lib/scoped";
import { useScrollSize } from "../lib/scrollSize";
import { useLinkFiles } from "../lib/galleryLink";
import { useTextScale, TEXT_SCALE_MAX, TEXT_SCALE_MIN } from "../lib/textScale";
import { DEFAULT_NAMES, WIDGETS, useWidgetNames, useWidgetPrefs } from "../components/SideWidgets";
import { useEffect, useRef, useState } from "react";
import { DEFAULT_DECO, api, newProfile, profileAvatar, onModelProgress, saveExportFile, type ApiProfile, type EngineStatus, type ExportInfo, type Hardware, type ModelFile, type ModelProgress, type Settings, type SteamStatus } from "../api";
import { CreateProfileModal, PASSCODE_NOTE, ProfileAvatar } from "../components/ProfileForms";
import { PersonasTab, ProfilePicture } from "../components/Personas";
import { ControllerTab } from "../components/ControllerTab";
import DecoTab, { ProfileCard } from "../components/DecoTab";
import { HiddenAccountsList } from "../components/HiddenAccounts";
import TransferDialog from "../components/TransferDialog";
import EmojiTab from "../components/EmojiTab";
import { Modal, useToast } from "../components/ui";
import { errText, fmtBytes } from "../lib/util";
import type { PhoneCheck, SessionState } from "../api";
import { useStore } from "../store";

type Tab = "profiles" | "custom" | "personas" | "models" | "voice" | "controller" | "privacy" | "about";
const TABS: [Tab, string][] = [["profiles", "Profiles"], ["custom", "Customization"], ["personas", "Personas"], ["models", "Models"], ["voice", "Voice"], ["controller", "Controller"], ["privacy", "Privacy"], ["about", "About"]];
/** Names of tabs that were merged into others: they open the new tab, with the right section unfolded. */
const OLD_TABS: Record<string, { tab: Tab; open?: "deco" | "emoji" }> = {
  profile: { tab: "profiles" }, deco: { tab: "profiles", open: "deco" }, chat: { tab: "custom" }, look: { tab: "custom" }, emoji: { tab: "custom", open: "emoji" },
};

/** A section that is folded away until it is opened (its content is not drawn while closed). */
function Fold({ title, hint, open, onToggle, testid, children }: { title: string; hint: string; open: boolean; onToggle: (o: boolean) => void; testid: string; children: React.ReactNode }) {
  return (
    <details className="card" style={{ marginTop: 24 }} open={open} data-testid={testid} onToggle={(e) => onToggle((e.currentTarget as HTMLDetailsElement).open)}>
      <summary style={{ cursor: "pointer", fontWeight: 600 }}>{title} <span className="tok" style={{ fontWeight: 400 }}>{hint}</span></summary>
      {open && <div style={{ marginTop: 12 }}>{children}</div>}
    </details>
  );
}

const ENDPOINTS: [string, string, string][] = [
  ["OpenAI", "https://api.openai.com/v1", "gpt-4o-mini"],
  ["OpenRouter", "https://openrouter.ai/api/v1", "meta-llama/llama-3.3-70b-instruct"],
  ["Ollama (this PC or LAN)", "http://localhost:11434/v1", "llama3.2"],
  ["LM Studio", "http://localhost:1234/v1", "local-model"],
];

export default function SettingsPage({ initialTab }: { initialTab?: string }) {
  const { settings, setSettings, refresh } = useStore();
  const toast = useToast();
  const start = TABS.find((t) => t[0] === initialTab) ? { tab: initialTab as Tab } : (OLD_TABS[initialTab ?? ""] ?? { tab: "models" as Tab });
  const [tab, setTab] = useState<Tab>(start.tab);
  const [decoOpen, setDecoOpen] = useState(start.open === "deco");
  const [emojiOpen, setEmojiOpen] = useState(start.open === "emoji");
  const [s, setS] = useState<Settings>(settings);
  // the name can also change from the Profile tab's own Save; keep this draft in step so it can't revert it
  useEffect(() => { setS((x) => (x.user_name === settings.user_name ? x : { ...x, user_name: settings.user_name })); }, [settings.user_name]);
  // decorations save the moment they change, so keep the draft in step with them (otherwise saving the rest would put the old ones back)
  useEffect(() => { setS((x) => (JSON.stringify(x.deco) === JSON.stringify(settings.deco) ? x : { ...x, deco: settings.deco })); }, [settings.deco]);
  const dirty = JSON.stringify(s) !== JSON.stringify(settings);
  const patch = (p: Partial<Settings>) => setS((x) => ({ ...x, ...p }));

  // Chat and Appearance settings save a moment after each change, so nothing in Customization needs the Save button
  const pending = useRef<Partial<Settings>>({});
  const timer = useRef<number | undefined>(undefined);
  const latest = useRef(settings); latest.current = settings;
  const [autoSaved, setAutoSaved] = useState(false);
  const flush = async () => {
    const p: Record<string, unknown> = { ...pending.current };
    // a half-typed number (a context size of 4 while typing 4096) is kept for later, never saved
    const bad = ("context_tokens" in p && Number(p.context_tokens) < 512) || ("max_tokens" in p && Number(p.max_tokens) < 16);
    if (bad) { const keep: Record<string, unknown> = {}; if (Number(p.context_tokens) < 512) keep.context_tokens = p.context_tokens; if (Number(p.max_tokens) < 16) keep.max_tokens = p.max_tokens; delete p.context_tokens; delete p.max_tokens; pending.current = keep as Partial<Settings>; } else pending.current = {};
    if (!Object.keys(p).length) return;
    try { await setSettings({ ...latest.current, ...(p as Partial<Settings>) }); setAutoSaved(true); window.setTimeout(() => setAutoSaved(false), 2000); } catch (e) { toast(errText(e), "err"); }
  };
  const patchSave = (p: Partial<Settings>) => { patch(p); pending.current = { ...pending.current, ...p }; window.clearTimeout(timer.current); timer.current = window.setTimeout(flush, 500); };
  useEffect(() => () => { window.clearTimeout(timer.current); void flush(); }, []); // eslint-disable-line react-hooks/exhaustive-deps

  const save = async () => {
    try { await setSettings(s); toast("Settings saved", "ok"); } catch (e) { toast(errText(e), "err"); }
  };

  return (
    <div className="page" style={{ maxWidth: 880 }}>
      <div className="page-head">
        <div><h1>Settings</h1></div>
        <div className="row">
          {autoSaved && !dirty && <span className="tok" data-testid="auto-saved">Saved ✓</span>}
          {dirty && <span className="tok">Unsaved changes</span>}
          <button className="btn primary" disabled={!dirty} onClick={save}>Save settings</button>
        </div>
      </div>
      <div className="tabs" role="tablist">
        {TABS.map(([k, l]) => <button key={k} role="tab" aria-selected={tab === k} className={`tab ${tab === k ? "on" : ""}`} onClick={() => setTab(k)}>{l}</button>)}
      </div>
      {tab === "profiles" && <>
        <ProfileTab s={s} patch={patch} />
        <Fold title="Decorations" hint="banner, wreath, nameplate and tag" open={decoOpen} onToggle={setDecoOpen} testid="fold-deco"><DecoTab noCard /></Fold>
      </>}
      {tab === "custom" && <>
        <h2 className="sect" style={{ borderTop: 0, marginTop: 0 }}>Chat</h2>
        <ChatTab s={s} patch={patchSave} />
        <h2 className="sect">Appearance</h2>
        <Look s={s} patch={patchSave} />
        <TrayCard s={s} patch={patchSave} />
        <Fold title="Emoji & stickers" hint="your emoji and sticker packs" open={emojiOpen} onToggle={setEmojiOpen} testid="fold-emoji"><EmojiTab /></Fold>
      </>}
      {tab === "personas" && <PersonasTab />}
      {tab === "models" && <Models s={s} patch={patch} onChanged={refresh} />}
      {tab === "controller" && <ControllerTab />}
      {tab === "voice" && <VoiceTab s={s} patch={patch} ensureSaved={async () => { if (dirty) await setSettings(s); }} />}
      {tab === "privacy" && <Privacy s={s} />}
      {tab === "about" && <About />}
    </div>
  );
}

/** What this phone could run, and why not if it can't. It never has a download button: a phone that can't run a model is just told so, and no phone is offered one before the app has an engine for phones. */
function PhoneCheckCard() {
  const [c, setC] = useState<PhoneCheck | null>(null);
  useEffect(() => { api.phoneCheck().then(setC).catch(() => {}); }, []);
  if (!c) return null;
  return (
    <div className="card" data-testid="phone-check" style={{ background: "var(--panel2)", marginTop: 10 }}>
      <h3>Could this phone run a built-in model?</h3>
      <p data-testid="phone-check-summary">{c.summary}</p>
      <div className="tok">This phone: about {c.ram_gb.toFixed(1)} GB of memory{c.free_gb != null ? `, about ${c.free_gb.toFixed(1)} GB of free storage` : ""}, {c.arm64 ? "a 64-bit ARM processor" : "not a 64-bit ARM processor"}.</div>
      <ul style={{ margin: "8px 0 0 18px", padding: 0 }}>
        {c.options.map((o) => (
          <li key={o.id} data-testid={`phone-option-${o.id}`}>
            {o.fits ? "✓" : "✕"} <b>{o.label}</b> <span className="tok">(about {o.size_gb.toFixed(1)} GB to download, wants about {o.min_ram_gb.toFixed(0)} GB of memory)</span>
            {o.note && <div className="hint" style={{ margin: "2px 0 4px" }}>{o.note}</div>}
          </li>
        ))}
      </ul>
      <div className="hint" style={{ marginTop: 8 }}>These limits are estimates, to be adjusted after trying real phones. Nothing is downloaded from here.</div>
    </div>
  );
}

function Models({ s, patch, onChanged }: { s: Settings; patch: (p: Partial<Settings>) => void; onChanged: () => void }) {
  const toast = useToast();
  const { info } = useStore();
  const [hw, setHw] = useState<Hardware | null>(null);
  const [models, setModels] = useState<ModelFile[]>([]);
  const [prog, setProg] = useState<Record<string, ModelProgress>>({});
  const [engine, setEngine] = useState<EngineStatus | null>(null);
  const [custom, setCustom] = useState({ url: "", file: "" });
  const [keyDraft, setKeyDraft] = useState("");
  const [keyPresent, setKeyPresent] = useState<Record<string, boolean>>({});
  const [testing, setTesting] = useState(false);

  const reload = async () => {
    setModels(await api.listModels());
    api.engineStatus().then(setEngine).catch(() => {});
    onChanged();
  };
  useEffect(() => {
    api.hardware().then(setHw);
    reload();
    (["openai", "anthropic"] as const).forEach((p) => api.hasApiKey(p).then((r) => setKeyPresent((k) => ({ ...k, [p]: r.present }))));
    const sub = onModelProgress((e) => {
      setProg((p) => ({ ...p, [e.file]: e }));
      if (e.done) { if (e.error) toast(`Download failed: ${e.error}`, "err"); else toast(`${e.file} is ready`, "ok"); reload(); }
    });
    return () => { sub.then((u) => u()); };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const download = async (url: string, file: string) => {
    setProg((p) => ({ ...p, [file]: { file, downloaded: 0, total: 0, done: false, error: null } }));
    try {
      await api.downloadModel(url, file);
      if (!s.local_model) patch({ local_model: file });
    } catch { /* surfaced through the progress event */ }
  };

  const provider = s.provider;
  const isCustom = provider.startsWith("custom:");
  const key = provider === "anthropic" ? "anthropic" : "openai";
  const saveKey = async () => {
    try {
      const where = await api.setApiKey(key, keyDraft);
      setKeyDraft("");
      setKeyPresent((k) => ({ ...k, [key]: where !== "none" }));
      toast(where === "keychain" ? "Key saved in your system keychain" : where === "file" ? "Key saved in a private file in the app folder (no keychain was available)" : "Key removed", "ok");
    } catch (e) { toast(errText(e), "err"); }
  };
  const test = async () => {
    setTesting(true);
    try {
      toast(`Connected. The model says: "${await api.testProvider()}"`, "ok");
    } catch (e) { toast(errText(e), "err"); } finally { setTesting(false); }
  };
  const insecure = provider === "openai" && s.openai_base_url.startsWith("http://") && !/^http:\/\/(localhost|127\.|10\.|192\.168\.|172\.(1[6-9]|2\d|3[01])\.)/.test(s.openai_base_url);

  return (
    <div style={{ display: "grid", gap: 18 }}>
      <div className="card">
        <h3>Where do replies come from?</h3>
        <div className="row" style={{ marginTop: 10 }}>
          {([["local", "🖥️ Built-in (on this device)"], ["openai", "☁️ OpenAI-compatible"], ["anthropic", "☁️ Anthropic"]] as const).map(([k, l]) => (
            <button key={k} className={`chip ${provider === k ? "on" : ""}`} style={{ padding: "6px 14px", fontSize: ".9rem" }} onClick={() => patch({ provider: k })}>{l}</button>
          ))}
          <button className={`chip ${isCustom ? "on" : ""}`} style={{ padding: "6px 14px", fontSize: ".9rem" }}
            onClick={() => {
              if (isCustom) return;
              if (s.profiles.length) patch({ provider: `custom:${s.profiles[0].id}` });
              else { const np = newProfile(); patch({ profiles: [np], provider: `custom:${np.id}` }); }
            }}>🔌 Other API{s.profiles.length ? ` (${s.profiles.length})` : ""}</button>
        </div>
        <p className="hint">
          {provider === "local" ? "Runs entirely on your computer. Nothing leaves it." : "Your messages are sent to that provider over an encrypted HTTPS connection, using your own API key (http:// addresses on your own network are also fine)."}
        </p>
      </div>

      {provider === "local" && (
        <div className="card">
          <h3>Models on this device</h3>
          {info && !info.local_engine ? (
            <>
              <p className="hint">The built-in engine isn't available on {info.platform} yet. Use a cloud provider, or point "OpenAI-compatible" at a model server on your home network (Ollama, LM Studio, or this app running on your PC).</p>
              {info.platform === "android" && <PhoneCheckCard />}
            </>
          ) : (
            <>
              {hw && <p className="hint">This computer has about {hw.total_ram_gb.toFixed(0)} GB of memory. The ★ pick should run comfortably.</p>}
              {hw?.presets.map((p) => {
                const have = models.some((m) => m.file === p.file);
                const pr = prog[p.file];
                const active = pr && !pr.done;
                const pct = pr && pr.total ? Math.min(100, (pr.downloaded / pr.total) * 100) : 0;
                return (
                  <div className="model-row" key={p.id}>
                    <div>
                      <b>{p.label}</b> {hw.recommended === p.id && <span className="chip on">★ recommended</span>}{!p.recommend && <span className="chip" data-testid="preset-community">community</span>} <span className="tok">{p.size_gb} GB</span>
                      <div className="hint">{p.blurb}</div>
                      {p.note ? <div className="hint" data-testid="preset-note" style={{ color: "var(--warn, #f4c76a)" }}>{p.note}</div> : null}
                      {active && <div className="bar" style={{ marginTop: 6 }}><div style={{ width: `${pct}%` }} /></div>}
                      {active && <div className="tok">{fmtBytes(pr.downloaded)}{pr.total ? ` of ${fmtBytes(pr.total)}` : ""}</div>}
                    </div>
                    <div className="row">
                      {have ? <span className="chip">Installed</span>
                        : active ? <button className="btn sm" onClick={() => api.cancelDownload(p.file)}>Cancel</button>
                        : <button className="btn primary sm" onClick={() => download(p.url, p.file)}>Download</button>}
                    </div>
                  </div>
                );
              })}
              <h3 style={{ marginTop: 20 }}>Your model files</h3>
              {models.length === 0 && <p className="hint">None yet. Download one above, or add your own below.</p>}
              {models.map((m) => (
                <div className="model-row" key={m.file}>
                  <div><b>{m.file}</b> <span className="tok">{fmtBytes(m.size)}</span></div>
                  <div className="row">
                    {s.local_model === m.file ? <span className="chip on">In use</span> : <button className="btn sm" onClick={() => patch({ local_model: m.file })}>Use this</button>}
                    <button className="btn danger sm" onClick={async () => {
                      if (!window.confirm(`Delete ${m.file}?`)) return;
                      try { await api.deleteModel(m.file); if (s.local_model === m.file) patch({ local_model: "" }); reload(); } catch (e) { toast(errText(e), "err"); }
                    }}>Delete</button>
                  </div>
                </div>
              ))}
              <h3 style={{ marginTop: 20 }}>Add any GGUF model</h3>
              <p className="hint">Paste a direct https link to a .gguf file (for example from Hugging Face). Or drop a file into the models folder inside the app data folder (see About).</p>
              <div className="row" style={{ flexWrap: "nowrap" }}>
                <input type="text" placeholder="https://huggingface.co/…/resolve/main/model.Q4_K_M.gguf" value={custom.url}
                  onChange={(e) => { const url = e.target.value; setCustom({ url, file: custom.file || decodeURIComponent(url.split("?")[0].split("/").pop() ?? "") }); }} />
                <input type="text" style={{ maxWidth: 260 }} placeholder="file name.gguf" value={custom.file} onChange={(e) => setCustom({ ...custom, file: e.target.value })} />
                <button className="btn" disabled={!custom.url.startsWith("https://") || !custom.file.toLowerCase().endsWith(".gguf")} onClick={() => download(custom.url, custom.file)}>Download</button>
              </div>
              <div className="row" style={{ marginTop: 16 }}>
                <label className="row"><input type="checkbox" checked={s.local_gpu} onChange={(e) => patch({ local_gpu: e.target.checked })} /> Use the graphics card when possible (Vulkan)</label>
                <div className="grow" />
                <span className="tok">Engine: {engine?.running ? `running · ${engine.backend}` : "idle (starts when you chat)"}</span>
                {engine?.running && <button className="btn sm" onClick={async () => { await api.stopEngine(); reload(); }}>Stop engine</button>}
              </div>
            </>
          )}
        </div>
      )}

      {isCustom && <OtherApi s={s} patch={patch} />}

      {(provider === "openai" || provider === "anthropic") && (
        <div className="card">
          <h3>{provider === "anthropic" ? "Anthropic" : "OpenAI-compatible server"}</h3>
          {provider === "openai" && (
            <>
              <div className="chips" style={{ margin: "8px 0 12px" }}>
                {ENDPOINTS.map(([n, u, m]) => <button key={n} className="chip" onClick={() => patch({ openai_base_url: u, openai_model: m })}>{n}</button>)}
              </div>
              <label className="f"><span>Base URL:</span><span><input type="text" value={s.openai_base_url} onChange={(e) => patch({ openai_base_url: e.target.value })} />
                {insecure && <div className="hint" style={{ color: "var(--danger)" }}>This address isn't encrypted (http://) and isn't on your local network. Use https:// so nobody can read your chats in transit.</div>}</span></label>
              <label className="f"><span>Model:</span><input type="text" value={s.openai_model} onChange={(e) => patch({ openai_model: e.target.value })} /></label>
            </>
          )}
          {provider === "anthropic" && (
            <label className="f"><span>Model:</span><input type="text" value={s.anthropic_model} onChange={(e) => patch({ anthropic_model: e.target.value })} /></label>
          )}
          <label className="f"><span>API key:</span>
            <span>
              <div className="row" style={{ flexWrap: "nowrap" }}>
                <input type="password" autoComplete="off" placeholder={keyPresent[key] ? "A key is saved (type to replace)" : provider === "openai" ? "Optional for local servers" : "sk-ant-…"} value={keyDraft} onChange={(e) => setKeyDraft(e.target.value)} />
                <button className="btn" disabled={!keyDraft && !keyPresent[key]} onClick={saveKey}>{keyDraft ? "Save key" : "Remove key"}</button>
              </div>
              <div className="hint">Stored in your system keychain when one is available, otherwise in a private file in the app folder. It's never shown again or sent anywhere except the provider above.</div>
            </span>
          </label>
          <button className="btn" onClick={test} disabled={testing}>{testing ? "Testing…" : "Test connection"}</button>
          <span className="hint"> Save settings first so the test uses them.</span>
        </div>
      )}
    </div>
  );
}

function ChatTab({ s, patch }: { s: Settings; patch: (p: Partial<Settings>) => void }) {
  return (
    <div className="card">
      <label className="f"><span>Context size:</span><span><input type="number" min={512} step={512} value={s.context_tokens} onChange={(e) => patch({ context_tokens: Number(e.target.value) })} /><div className="hint">How much of the chat the model can see (tokens). Bigger remembers more but uses more memory. 4096 is a safe start.</div></span></label>
      <label className="f"><span>Max reply length:</span><input type="number" min={16} step={16} value={s.max_tokens} onChange={(e) => patch({ max_tokens: Number(e.target.value) })} /></label>
      <label className="f"><span>Creativity ({s.temperature.toFixed(2)}):</span><input type="range" min={0} max={2} step={0.05} value={s.temperature} onChange={(e) => patch({ temperature: Number(e.target.value) })} /></label>
      <label className="f"><span>Top-p ({s.top_p.toFixed(2)}):</span><input type="range" min={0.1} max={1} step={0.05} value={s.top_p} onChange={(e) => patch({ top_p: Number(e.target.value) })} /></label>
      <label className="f"><span>Default system prompt:</span><span><textarea value={s.default_system} placeholder="Leave empty for the built-in roleplay prompt." onChange={(e) => patch({ default_system: e.target.value })} /><div className="hint">Use {"{{char}}"} and {"{{user}}"}.</div></span></label>
      <label className="f"><span>Novel writing:</span><span>
        <span className="row" style={{ gap: 8, flexWrap: "wrap" }}>
          <input type="number" min={0} max={100000} aria-label="Requests a day for novels" data-testid="novel-limit" value={s.novel_daily_limit} onChange={(e) => patch({ novel_daily_limit: Math.max(0, Number(e.target.value) || 0) })} style={{ width: 100 }} />
          <span>requests a day</span>
          <button type="button" className="btn sm" onClick={() => patch({ novel_daily_limit: 40, novel_reserve: 5 })}>Free model (40 a day)</button>
          <button type="button" className="btn sm" onClick={() => patch({ novel_daily_limit: 0 })}>No limit</button>
        </span>
        <div className="hint">When you ask for a novel, it takes one request per chapter. If your model is free or has a daily allowance, enter it here (0 means none): the story is planned to fit what is left today, and it stops after a finished chapter, never in the middle of one. Only requests made by the novel writer are counted.</div>
        <span className="row" style={{ gap: 8, marginTop: 6 }}><input type="number" min={0} max={1000} aria-label="Requests kept for chatting" value={s.novel_reserve} onChange={(e) => patch({ novel_reserve: Math.max(0, Number(e.target.value) || 0) })} style={{ width: 100 }} /><span>kept back for chatting</span></span>
      </span></label>
      <label className="f"><span>Character prompts:</span><label className="row"><input type="checkbox" checked={s.use_card_system_prompt} onChange={(e) => patch({ use_card_system_prompt: e.target.checked })} /> Use each card's own system prompt and post-history instructions</label></label>
    </div>
  );
}

const VOICE_PRESETS: [string, string, string, string][] = [
  ["OpenAI", "https://api.openai.com/v1", "whisper-1", "Cloud: needs an OpenAI API key"],
  ["Groq", "https://api.groq.com/openai/v1", "whisper-large-v3-turbo", "Cloud: fast, has a free tier"],
  ["This computer", "http://127.0.0.1:8080/v1", "whisper-1", "Fully offline: run a local Whisper server (see below)"],
];

function VoiceTab({ s, patch, ensureSaved }: { s: Settings; patch: (p: Partial<Settings>) => void; ensureSaved: () => Promise<void> }) {
  const toast = useToast();
  const [keyDraft, setKeyDraft] = useState("");
  const [hasKey, setHasKey] = useState(false);
  const [testing, setTesting] = useState(false);
  useEffect(() => { api.hasApiKey("stt").then((r) => setHasKey(r.present)).catch(() => {}); }, []);
  const insecure = s.stt_url.startsWith("http://") && !/^http:\/\/(localhost|127\.|10\.|192\.168\.|172\.(1[6-9]|2\d|3[01])\.|\[::1\])/.test(s.stt_url);
  const saveKey = async () => {
    try {
      const where = await api.setApiKey("stt", keyDraft);
      setKeyDraft(""); setHasKey(where !== "none");
      toast(where === "none" ? "Key removed" : "Key saved", "ok");
    } catch (e) { toast(errText(e), "err"); }
  };
  const test = async () => {
    setTesting(true);
    try { await ensureSaved(); toast(await api.testVoice(), "ok"); } catch (e) { toast(errText(e), "err"); } finally { setTesting(false); }
  };
  return (
    <div className="card">
      <h3>Voice input</h3>
      <p className="hint" style={{ margin: "6px 0 12px" }}>
        The <b>🎤 button</b> in a chat listens to you, turns your speech into text with the speech-to-text server below, and sends it, so the character
        can hear you and answer. Nothing is recorded unless you press the mic, and the recording is sent only to the server you pick here.
      </p>
      <div className="chips" style={{ margin: "0 0 12px" }}>
        {VOICE_PRESETS.map(([n, u, m, tip]) => <button key={n} className={`chip ${s.stt_url === u ? "on" : ""}`} title={tip} onClick={() => patch({ stt_url: u, stt_model: m })}>{n}</button>)}
      </div>
      <label className="f"><span>Server address:</span><span><input type="text" value={s.stt_url} onChange={(e) => patch({ stt_url: e.target.value })} aria-label="Voice server address" />
        {insecure && <div className="hint" style={{ color: "var(--danger)" }}>This address isn't encrypted (http://) and isn't on your local network. Use https:// so nobody can listen in.</div>}</span></label>
      <label className="f"><span>Model:</span><input type="text" value={s.stt_model} onChange={(e) => patch({ stt_model: e.target.value })} aria-label="Voice model" /></label>
      <label className="f"><span>Language:</span><span><input type="text" placeholder="Auto-detect" maxLength={8} value={s.stt_language} onChange={(e) => patch({ stt_language: e.target.value })} aria-label="Voice language" />
        <div className="hint">Optional: a code like en, es, ja. Leave empty to let the server work it out.</div></span></label>
      <label className="f"><span>API key:</span>
        <span>
          <div className="row" style={{ flexWrap: "nowrap" }}>
            <input type="password" autoComplete="off" placeholder={hasKey ? "A key is saved (type to replace)" : "Optional for a server on your own computer"} value={keyDraft} onChange={(e) => setKeyDraft(e.target.value)} aria-label="Voice API key" />
            <button className="btn" disabled={!keyDraft && !hasKey} onClick={saveKey}>{keyDraft ? "Save key" : "Remove key"}</button>
          </div>
          <div className="hint">Stored the same way as your chat keys (system keychain when available), and sent only to the server above.</div>
        </span>
      </label>
      <label className="f"><span>After listening:</span><label className="row"><input type="checkbox" checked={s.stt_auto_send} onChange={(e) => patch({ stt_auto_send: e.target.checked })} /> Send what I said straight away (otherwise it goes into the message box so you can check it first)</label></label>
      <button className="btn" onClick={test} disabled={testing}>{testing ? "Testing…" : "Test connection"}</button>
      <span className="hint"> Uses the settings above (they are saved first).</span>
      <h3 style={{ marginTop: 18 }}>Fully offline voice</h3>
      <p className="hint" style={{ marginTop: 6 }}>
        Run any local server that offers <code>/v1/audio/transcriptions</code>, for example <b>whisper.cpp</b>'s <code>whisper-server</code>, then pick <i>This computer</i>
        and adjust the port. Your voice then never leaves your machine. For the best experience, pair voice with a fast model (a cloud API, or a local model that fits your hardware),
        since the reply starts only after the model has read what you said.
      </p>
    </div>
  );
}

/** Keep the app running in the system tray (desktop): minimizing and/or closing the window puts it in the tray, whose menu opens Tokenator, the chats, the characters, the Gallery or Settings. */
function TrayCard({ s, patch }: { s: Settings; patch: (p: Partial<Settings>) => void }) {
  const toast = useToast();
  const [can, setCan] = useState(false);
  useEffect(() => { void api.trayAvailable().then(setCan).catch(() => setCan(false)); }, []);
  if (!can) return null;
  const change = async (p: { tray_minimize?: boolean; tray_close?: boolean }) => {
    const m = p.tray_minimize ?? s.tray_minimize, c = p.tray_close ?? s.tray_close;
    try { await api.setTrayMode(m, c); patch(p); } catch (e) { toast(errText(e), "err"); }
  };
  return (
    <div className="card" style={{ marginTop: 14 }} data-testid="tray-card">
      <h3 style={{ marginTop: 0 }}>System tray</h3>
      <p className="hint" style={{ marginTop: 0 }}>Keep the app running in the tray (the little icons by the clock) instead of closing it. Its icon has a menu that opens Tokenator, your chats, your characters, the Gallery or Settings, or quits; clicking the icon shows or hides the window.</p>
      <label className="check" style={{ display: "flex", gap: 8, margin: "6px 0" }}><input type="checkbox" checked={s.tray_minimize} data-testid="tray-minimize" onChange={(e) => void change({ tray_minimize: e.target.checked })} /><span>Put the app in the tray when I minimize the window</span></label>
      <label className="check" style={{ display: "flex", gap: 8, margin: "6px 0" }}><input type="checkbox" checked={s.tray_close} data-testid="tray-close" onChange={(e) => void change({ tray_close: e.target.checked })} /><span>Keep the app running in the tray when I close the window <small className="muted" style={{ display: "block" }}>Choose Quit in the tray menu to really stop it. Starting the app again always brings its window back.</small></span></label>
    </div>
  );
}

function Look({ s, patch }: { s: Settings; patch: (p: Partial<Settings>) => void }) {
  return (
    <div className="card">
      <h3>Theme</h3>
      <div className="row" style={{ marginTop: 10 }}>
        {[["dusk", "Dusk"], ["midnight", "Midnight"], ["paper", "Paper (light)"]].map(([k, l]) => (
          <button key={k} className={`chip ${s.theme === k ? "on" : ""}`} style={{ padding: "6px 14px", fontSize: ".9rem" }} onClick={() => { patch({ theme: k }); document.documentElement.dataset.theme = k; }}>{l}</button>
        ))}
      </div>
      <h3 style={{ marginTop: 22 }}>Side bar order</h3>
      <div className="row" style={{ marginTop: 10 }}>
        <button className="btn sm" onClick={() => { try { sdel("dorms.nav.order"); } catch { /* storage unavailable */ } window.dispatchEvent(new Event("dorms-nav-order")); }}>Reset the side bar order</button>
        <span className="hint">Hold a side bar item and drag it to where you want it. Prompts stays at the bottom. The order is kept on this device.</span>
      </div>
      <h3 style={{ marginTop: 22 }}>Side bar extras</h3>
      <SideExtras />
      <h3 style={{ marginTop: 22 }}>Scroll bars</h3>
      <ScrollBarSetting />
      <h3 style={{ marginTop: 22 }}>Text size in chats</h3>
      <TextSizeSetting />
      <GalleryLinkSetting />
      <SteamSetting />
    </div>
  );
}

/** Which extras show under Prompts in the side bar. Kept on this device. */
function SideExtras() {
  const [prefs, set] = useWidgetPrefs();
  const [names, setName, resetNames] = useWidgetNames();
  return (
    <div style={{ display: "grid", gap: 6, marginTop: 10 }}>
      {WIDGETS.map((w) => (
        <div key={w.id} className="row" style={{ gap: 8, flexWrap: "wrap" }}>
          <label className="row" style={{ gap: 8, cursor: "pointer", minWidth: 190 }}>
            <input type="checkbox" style={{ width: "auto", minHeight: 0 }} checked={prefs[w.id]} data-widget={w.id} onChange={(e) => set(w.id, e.target.checked)} /> {w.label}
          </label>
          <input type="text" key={names[w.id]} defaultValue={names[w.id] === DEFAULT_NAMES[w.id] ? "" : names[w.id]} maxLength={24} placeholder={`Called "${DEFAULT_NAMES[w.id]}"`} aria-label={`Name for ${w.label}`} data-testid={`name-${w.id}`} style={{ maxWidth: 230 }}
            onBlur={(e) => { if (e.target.value.trim() !== (names[w.id] === DEFAULT_NAMES[w.id] ? "" : names[w.id])) setName(w.id, e.target.value); }} onKeyDown={(e) => { if (e.key === "Enter") (e.target as HTMLInputElement).blur(); }} />
        </div>
      ))}
      <div className="row"><button className="btn sm" onClick={resetNames}>Use the usual names</button><span className="hint">You can also double-click a section's name in the side bar, or press its ✎, to rename it. Kept on this device.</span></div>
      <div className="hint">Recent chats, the characters you've marked as favorites (as many as you like), the ones you talk to most, and a picture frame that shows the character you talked to last (click it to go back to that chat).</div>
    </div>
  );
}

/** Wide scroll bars (easier to grab) or the thinner size they used to be. Either way the handle thickens when the pointer is near it. Kept for the profile. */
function ScrollBarSetting() {
  const [size, set] = useScrollSize();
  return (
    <div style={{ display: "grid", gap: 6, marginTop: 10 }}>
      <label className="row" style={{ gap: 8, cursor: "pointer" }}>
        <input type="checkbox" style={{ width: "auto", minHeight: 0 }} checked={size === "wide"} data-testid="scroll-wide" onChange={(e) => set(e.target.checked ? "wide" : "slim")} /> Wider scroll bars
      </label>
      <div className="hint">Makes the strip you click and drag easier to hit. Turn it off for the thinner size they used to have. Either way, a scroll bar's handle gets thicker and brighter when the pointer is on it or near it. Kept for your profile.</div>
    </div>
  );
}

/** Gallery files: copy them in (the default) or just remember where they are. Desktop only. Kept for the profile. */
function GalleryLinkSetting() {
  const { info } = useStore();
  const [on, set] = useLinkFiles();
  if (info?.platform === "android") return null;
  return (
    <div data-testid="gallery-link-setting">
      <h3 style={{ marginTop: 22 }}>Gallery files</h3>
      <label className="row" style={{ gap: 8, cursor: "pointer", marginTop: 10 }}>
        <input type="checkbox" style={{ width: "auto", minHeight: 0 }} checked={on} data-testid="gallery-link-toggle" onChange={(e) => set(e.target.checked)} /> Link files instead of copying them
      </label>
      <div className="hint" style={{ marginTop: 6 }}>When on, adding files to a character's gallery (with the picture chooser) remembers where each file is on your computer instead of making a copy, so big videos take no extra space and have no size limit. The app never changes, moves or deletes your file; if you move it, it stops showing. Linked files aren't included in backups. Pictures from a link, pasted pictures and dropped files are still copied. Kept for your profile.</div>
    </div>
  );
}

/** "Add to Steam": puts this app in your Steam library as a non-Steam game, so it can be started from Steam (and from a Steam Deck). Desktop only. */
function SteamSetting() {
  const toast = useToast();
  const [st, setSt] = useState<SteamStatus | null>(null);
  const [user, setUser] = useState(""), [busy, setBusy] = useState(false), [note, setNote] = useState("");
  const load = async () => { try { const s = await api.steamStatus(); setSt(s); setUser((u) => (s.users.some((x) => x.id === u) ? u : s.users[0]?.id ?? "")); } catch { setSt(null); } };
  useEffect(() => { void load(); }, []);
  if (!st || !st.supported) return null;
  const me = st.users.find((x) => x.id === user);
  const run = async (add: boolean) => {
    setBusy(true); setNote("");
    try { setNote(add ? await api.steamAdd(user) : await api.steamRemove(user)); await load(); } catch (e) { toast(errText(e), "err"); } finally { setBusy(false); }
  };
  return (
    <div data-testid="steam-setting">
      <h3 style={{ marginTop: 22 }}>Steam</h3>
      {!st.found ? <div className="hint" data-testid="steam-missing">Steam wasn't found on this computer, so there is nothing to add this app to. (Install Steam and log in once, then come back.)</div> : (
        <div style={{ display: "grid", gap: 8, marginTop: 10 }}>
          <div className="hint">Adds Desktop College Dorms to your Steam library as a non-Steam game, so you can start it from Steam (and from a Steam Deck). Nothing else in Steam is changed, and a copy of Steam's list is kept the first time.</div>
          {st.users.length > 1 ? (
            <label className="field" style={{ maxWidth: 360 }}><span>Steam account</span>
              <select value={user} aria-label="Steam account" data-testid="steam-user" onChange={(e) => setUser(e.target.value)}>
                {st.users.map((u) => <option key={u.id} value={u.id}>{u.name || `Account ${u.id}`}{u.added ? " (added)" : ""}</option>)}
              </select></label>
          ) : null}
          {st.running === true ? <div className="banner" role="status" data-testid="steam-running">Steam is running. Close it completely first (right-click its icon and choose Exit), then press <b>Check again</b>. Steam would undo the change when it closes.</div> : null}
          <div className="row" style={{ gap: 8, flexWrap: "wrap" }}>
            <button className="btn primary" disabled={busy || !user || st.running === true} data-testid="steam-add" onClick={() => void run(true)}>{me?.added ? "Update in Steam" : "Add to Steam"}</button>
            {me?.added ? <button className="btn" disabled={busy || st.running === true} data-testid="steam-remove" onClick={() => void run(false)}>Remove from Steam</button> : null}
            {st.running === true ? <button className="btn" data-testid="steam-recheck" onClick={() => void load()}>Check again</button> : null}
          </div>
          {note ? <div className="hint" role="status" data-testid="steam-note">{note}</div> : null}
          <div className="hint">Steam will start <code>{st.exe || "this app"}</code>. If you move or update the app to another place, press <b>Update in Steam</b> again.</div>
        </div>
      )}
    </div>
  );
}

/** The size of the text in chats, with a sample that changes as you move the slider. It is kept on this device. */
function TextSizeSetting() {
  const [v, set] = useTextScale();
  return (
    <div style={{ display: "grid", gap: 10, marginTop: 10 }}>
      <div className="row">
        <input type="range" aria-label="Text size" min={TEXT_SCALE_MIN * 100} max={TEXT_SCALE_MAX * 100} step={5} value={Math.round(v * 100)} onChange={(e) => set(Number(e.target.value) / 100)} style={{ maxWidth: 360 }} />
        <b data-testid="text-size-value">{Math.round(v * 100)}%</b>
        <button className="btn sm" disabled={v === 1} onClick={() => set(1)}>Reset</button>
      </div>
      <div className="msgs" data-testid="text-size-sample" style={{ flex: "none", padding: 12, border: "1px solid var(--line)", borderRadius: 10 }}>
        <div className="msg"><div /><div><div className="who">Mira <small>sample</small></div><div className="txt">*She looks up from her book and smiles.* “There you are! I was just about to make some tea. Want some?”</div></div></div>
      </div>
      <div className="hint">This makes the text bigger (or smaller) in your chats. You can also change it from the chat itself, next to the other chat options. It only changes this device.</div>
    </div>
  );
}

const PRESETS: [string, Partial<ApiProfile>][] = [
  ["OpenRouter", { base_url: "https://openrouter.ai/api/v1", format: "openai" }],
  ["Groq", { base_url: "https://api.groq.com/openai/v1", format: "openai" }],
  ["Together", { base_url: "https://api.together.xyz/v1", format: "openai" }],
  ["Mistral", { base_url: "https://api.mistral.ai/v1", format: "openai" }],
  ["DeepSeek", { base_url: "https://api.deepseek.com/v1", format: "openai" }],
  ["xAI", { base_url: "https://api.x.ai/v1", format: "openai" }],
  ["Ollama / LM Studio (this network)", { base_url: "http://localhost:11434/v1", format: "openai", auth: "none" }],
  ["Anthropic-style", { base_url: "https://api.anthropic.com", format: "anthropic" }],
];

/** Saved profiles for any API that speaks the OpenAI chat or Anthropic messages format. */
function OtherApi({ s, patch }: { s: Settings; patch: (p: Partial<Settings>) => void }) {
  const toast = useToast();
  const selId = s.provider.slice("custom:".length);
  const prof = s.profiles.find((p) => p.id === selId) ?? s.profiles[0];
  const [keyDraft, setKeyDraft] = useState("");
  const [hasKey, setHasKey] = useState(false);
  const [models, setModels] = useState<string[]>([]);
  const [busy, setBusy] = useState<"" | "test" | "models">("");

  useEffect(() => {
    setKeyDraft(""); setModels([]);
    if (prof) api.hasApiKey(`custom-${prof.id}`).then((r) => setHasKey(r.present)).catch(() => setHasKey(false));
  }, [prof?.id]);

  if (!prof) return null;
  const upd = (p: Partial<ApiProfile>) => patch({ profiles: s.profiles.map((x) => (x.id === prof.id ? { ...x, ...p } : x)) });
  const insecure = prof.base_url.startsWith("http://") && !/^http:\/\/(localhost|127\.|10\.|192\.168\.|172\.(1[6-9]|2\d|3[01])\.|[^/.:]+(:|\/|$))/.test(prof.base_url);
  const badJson = prof.extra_body.trim() !== "" && (() => { try { const v = JSON.parse(prof.extra_body); return typeof v !== "object" || Array.isArray(v) || v === null; } catch { return true; } })();

  const saveKey = async () => {
    try {
      const where = await api.setApiKey(`custom-${prof.id}`, keyDraft);
      setKeyDraft(""); setHasKey(where !== "none");
      toast(where === "keychain" ? "Key saved in your system keychain" : where === "file" ? "Key saved in a private file in the app folder (no keychain was available)" : "Key removed", "ok");
    } catch (e) { toast(errText(e), "err"); }
  };
  const fetchModels = async () => {
    setBusy("models");
    try {
      const m = await api.listRemoteModels(prof);
      setModels(m);
      toast(m.length ? `Found ${m.length} models` : "Connected, but the server didn't list any models. Type the name yourself.", m.length ? "ok" : "info");
    } catch (e) { toast(errText(e), "err"); } finally { setBusy(""); }
  };
  const test = async () => {
    setBusy("test");
    try { toast(`Connected. The model says: "${await api.testProfile(prof)}"`, "ok"); }
    catch (e) { toast(errText(e), "err"); } finally { setBusy(""); }
  };
  const remove = async () => {
    if (!window.confirm(`Remove "${prof.name}"? Its saved key is deleted too.`)) return;
    await api.setApiKey(`custom-${prof.id}`, "").catch(() => {});
    const rest = s.profiles.filter((x) => x.id !== prof.id);
    patch({ profiles: rest, provider: rest.length ? `custom:${rest[0].id}` : "local" });
  };

  return (
    <div className="card">
      <h3>Other API</h3>
      <p className="hint">Connect any service or server that uses the OpenAI chat format (most of them) or Anthropic's. Copy the base URL and model name from the provider's docs. You can save several and switch between them.</p>
      <div className="chips" style={{ margin: "10px 0 14px" }}>
        {s.profiles.map((p) => (
          <button key={p.id} className={`chip ${p.id === prof.id ? "on" : ""}`} onClick={() => patch({ provider: `custom:${p.id}` })}>{p.name || "Unnamed"}</button>
        ))}
        <button className="chip" onClick={() => { const np = newProfile(); np.name = `API ${s.profiles.length + 1}`; patch({ profiles: [...s.profiles, np], provider: `custom:${np.id}` }); }}>＋ Add another</button>
      </div>

      <label className="f"><span>Quick fill:</span>
        <span className="chips">{PRESETS.map(([n, p]) => <button key={n} className="chip" onClick={() => upd({ ...p, name: prof.name === "My API" || /^API \d+$/.test(prof.name) ? n : prof.name })}>{n}</button>)}</span>
      </label>
      <label className="f"><span>Name:</span><input type="text" value={prof.name} onChange={(e) => upd({ name: e.target.value })} /></label>
      <label className="f"><span>Format:</span>
        <span>
          <select value={prof.format} onChange={(e) => upd({ format: e.target.value as ApiProfile["format"] })}>
            <option value="openai">OpenAI-style (chat completions): works with most services</option>
            <option value="anthropic">Anthropic-style (messages)</option>
          </select>
        </span>
      </label>
      <label className="f"><span>Base URL:</span>
        <span>
          <input type="text" placeholder="https://api.example.com/v1" value={prof.base_url} onChange={(e) => upd({ base_url: e.target.value.trim() })} />
          {insecure && <div className="hint" style={{ color: "var(--danger)" }}>This address isn't encrypted (http://) and isn't on your local network. Use https:// so nobody can read your chats in transit.</div>}
        </span>
      </label>
      <label className="f"><span>Model:</span>
        <span>
          <div className="row" style={{ flexWrap: "nowrap" }}>
            <input type="text" list="other-api-models" placeholder="model name" value={prof.model} onChange={(e) => upd({ model: e.target.value })} />
            <button className="btn" disabled={!prof.base_url || busy !== ""} onClick={fetchModels}>{busy === "models" ? "Asking…" : "Fetch list"}</button>
          </div>
          <datalist id="other-api-models">{models.map((m) => <option key={m} value={m} />)}</datalist>
          {models.length > 0 && <div className="hint">{models.length} models available. Start typing to pick one.</div>}
        </span>
      </label>
      <label className="f"><span>API key:</span>
        <span>
          <div className="row" style={{ flexWrap: "nowrap" }}>
            <input type="password" autoComplete="off" placeholder={hasKey ? "A key is saved (type to replace)" : "Paste your key (optional for local servers)"} value={keyDraft} onChange={(e) => setKeyDraft(e.target.value)} />
            <button className="btn" disabled={!keyDraft && !hasKey} onClick={saveKey}>{keyDraft ? "Save key" : "Remove key"}</button>
          </div>
          <div className="hint">Stored in your system keychain when one is available, otherwise in a private file in the app folder.</div>
        </span>
      </label>

      <details style={{ marginTop: 8 }}>
        <summary style={{ cursor: "pointer", fontWeight: 600 }}>Advanced (for unusual APIs)</summary>
        {prof.format === "openai" && (
          <>
            <label className="f"><span>Chat path:</span><span><input type="text" value={prof.chat_path} onChange={(e) => upd({ chat_path: e.target.value })} /><div className="hint">Added to the base URL. Almost always /chat/completions.</div></span></label>
            <label className="f"><span>Key is sent as:</span>
              <span>
                <select value={prof.auth} onChange={(e) => upd({ auth: e.target.value as ApiProfile["auth"] })}>
                  <option value="bearer">Authorization: Bearer … (most common)</option>
                  <option value="x-api-key">x-api-key header</option>
                  <option value="header">A header name I choose</option>
                  <option value="none">Not sent (no key needed)</option>
                </select>
                {prof.auth === "header" && <input type="text" style={{ marginTop: 8 }} placeholder="Header name, e.g. X-API-Token" value={prof.auth_header} onChange={(e) => upd({ auth_header: e.target.value })} />}
              </span>
            </label>
          </>
        )}
        <label className="f"><span>Extra headers:</span>
          <span style={{ display: "grid", gap: 6 }}>
            {prof.headers.map((h, i) => (
              <div className="row" key={i} style={{ flexWrap: "nowrap" }}>
                <input type="text" placeholder="Name" value={h.name} onChange={(e) => upd({ headers: prof.headers.map((x, j) => (j === i ? { ...x, name: e.target.value } : x)) })} />
                <input type="text" placeholder="Value" value={h.value} onChange={(e) => upd({ headers: prof.headers.map((x, j) => (j === i ? { ...x, value: e.target.value } : x)) })} />
                <button className="btn danger sm" onClick={() => upd({ headers: prof.headers.filter((_, j) => j !== i) })}>✕</button>
              </div>
            ))}
            <button className="btn sm" style={{ justifySelf: "start" }} onClick={() => upd({ headers: [...prof.headers, { name: "", value: "" }] })}>＋ Add header</button>
            <div className="hint">Sent with every request. Saved in your settings (not the keychain), so don't put secrets here; use the key field.</div>
          </span>
        </label>
        <label className="f"><span>Extra JSON:</span>
          <span>
            <textarea style={{ minHeight: 70, fontFamily: "monospace" }} placeholder={'{"provider": {"order": ["x"]}}'} value={prof.extra_body} onChange={(e) => upd({ extra_body: e.target.value })} />
            <div className="hint" style={badJson ? { color: "var(--danger)" } : undefined}>{badJson ? "This must be a JSON object, like {\"key\": \"value\"}." : "Merged into every request body, for provider-specific options. Can override temperature, max_tokens, etc."}</div>
          </span>
        </label>
      </details>

      <div className="row" style={{ marginTop: 14 }}>
        <button className="btn" onClick={test} disabled={busy !== "" || !prof.base_url || !prof.model || badJson}>{busy === "test" ? "Testing…" : "Test connection"}</button>
        <span className="hint grow">Uses the key you've saved above.</span>
        <button className="btn danger" onClick={remove}>Remove this API</button>
      </div>
    </div>
  );
}

function Privacy({ s }: { s: Settings }) {
  const custom = s.profiles.find((p) => `custom:${p.id}` === s.provider);
  return (
    <div className="card" style={{ display: "grid", gap: 10 }}>
      <h3>What stays on your device</h3>
      <p>Your characters, chats, images, videos, VRM models, and settings are stored only in the app's data folder. Profiles are local to this device: there is no online account, no sync, and no analytics.</p>
      <h3>Profiles and passcodes</h3>
      <p>Each profile has its own characters, chats, settings and API keys, and guest mode keeps its own separate space. A passcode keeps other people on this computer out of your profile inside the app. It does <b>not</b> encrypt files on disk, so anyone with access to your user account on this computer could still read the data folder. Eject and backup files are not encrypted either, and never contain API keys or passcodes.</p>
      <h3>When you use the built-in model</h3>
      <p>Nothing leaves your computer. The engine only listens on your own machine (127.0.0.1).</p>
      <h3>When you use a cloud provider</h3>
      <p>Each message and the character context needed to answer it are sent to the provider you picked, over an encrypted HTTPS (TLS) connection, so your internet provider, mobile carrier, or Wi-Fi network can see that you connected to that service but not what you said. The provider itself does receive your text, so check its privacy policy.</p>
      <p>Right now you're using: <b>{s.provider === "local" ? "the built-in model (fully offline)" : s.provider === "anthropic" ? "Anthropic (cloud)" : custom ? `${custom.name} (${custom.base_url || "no address yet"})` : `${s.openai_base_url}`}</b>.</p>
      <h3>Model downloads</h3>
      <p>The only other network use is downloading model files when you ask for them.</p>
    </div>
  );
}

function About() {
  const { info } = useStore();
  return (
    <div className="card">
      <div className="kv">
        <span>Version</span><b>{info?.version}</b>
        <span>Platform</span><b>{info?.platform}{info?.portable ? " (portable)" : ""}</b>
        <span>Data folder</span><b>{info?.data_dir}</b>
        <span>Built-in engine</span><b>{info?.local_engine ? "llama.cpp (bundled)" : "not available on this platform"}</b>
      </div>
      <p className="hint" style={{ marginTop: 14 }}>
        To back up or move everything, copy the data folder. {info?.portable ? "In the portable build it sits right next to the program, so copying that folder moves your whole setup." : ""}
      </p>
    </div>
  );
}

function plural(n: number, w: string) { return `${n} ${w}${n === 1 ? "" : "s"}`; }
const summary = (i: ExportInfo) => `${plural(i.characters, "character")}, ${plural(i.chats, "chat")}, ${plural(i.messages, "message")}, ${plural(i.media, "media file")} (${fmtBytes(i.size)})`;

function ProfileTab({ s, patch }: { s: Settings; patch: (p: Partial<Settings>) => void }) {
  const { session, setSession, refresh } = useStore();
  const toast = useToast();
  const p = session.profile;
  const [name, setName] = useState(p?.display_name ?? "");
  const [pc, setPc] = useState({ current: "", next: "", again: "" });
  const [modal, setModal] = useState<null | "claim" | "export" | "eject" | "delete" | "wifi">(null);

  useEffect(() => setName(p?.display_name ?? ""), [p?.display_name]);

  const saveName = async () => {
    try { setSession(await api.updateProfile(name)); await refresh(); toast("Name saved", "ok"); } catch (e) { toast(errText(e), "err"); }
  };
  const savePasscode = async (remove?: boolean) => {
    if (!remove && pc.next !== pc.again) return toast("The two new passcodes don't match.", "err");
    try {
      setSession(await api.setPasscode(pc.current, remove ? "" : pc.next));
      setPc({ current: "", next: "", again: "" });
      toast(remove ? "Passcode removed" : "Passcode saved", "ok");
    } catch (e) { toast(errText(e), "err"); }
  };
  const signOut = async () => { try { setSession(await api.signOut()); } catch (e) { toast(errText(e), "err"); } };

  return (
    <div style={{ display: "grid", gap: 18 }}>
      <ProfileCard deco={s.deco ?? DEFAULT_DECO} name={p?.handle ?? "Guest"} src={profileAvatar(p)} frame={p?.avatar_frame} />
      <div className="card">
        <div className="row" style={{ gap: 14 }}>
          <ProfileAvatar name={p?.handle ?? "Guest"} size={64} src={profileAvatar(p)} frame={p?.avatar_frame} />
          <div className="grow" style={{ minWidth: 200 }}>
            <h3>{p ? p.handle : "Guest"}</h3>
            <ProfilePicture />
            <div className="hint">{p ? "A profile on this device. Its characters, chats and keys are separate from every other profile." : "Guest space. Nothing here is tied to a profile."}</div>
          </div>
          <button className="btn" onClick={signOut}>Switch profile</button>
        </div>
        {!p && (
          <div className="banner" style={{ marginTop: 14, marginBottom: 0 }}>
            <span style={{ fontSize: "1.3rem" }}>🔖</span>
            <div className="grow">Want your chats tied to a name, with an optional passcode? Make the guest space a real profile. Everything moves over.</div>
            <button className="btn primary sm" onClick={() => setModal("claim")}>Make this a real profile</button>
          </div>
        )}
      </div>

      <div className="card">
        <h3>How you appear in chats</h3>
        {p ? (
          <label className="f"><span>Your name:</span>
            <span className="row" style={{ flexWrap: "nowrap" }}>
              <input type="text" maxLength={40} value={name} onChange={(e) => setName(e.target.value)} />
              <button className="btn" disabled={!name.trim() || name.trim() === p.display_name} onClick={saveName}>Save name</button>
            </span>
          </label>
        ) : (
          <label className="f"><span>Your name:</span><input type="text" value={s.user_name} onChange={(e) => patch({ user_name: e.target.value })} /></label>
        )}
        <div className="hint" style={{ margin: "4px 0 0" }}>To describe who you are for the characters (looks, background, how you like to play), make a persona in the Personas tab. Personas are optional.</div>
      </div>

      <HiddenAccountsList hidden={session.hidden_profiles ?? []} onSession={setSession} />

      {p && (
        <div className="card">
          <h3>Passcode</h3>
          <p className="hint">{PASSCODE_NOTE}</p>
          <div style={{ display: "grid", gap: 8, maxWidth: 420 }}>
            {p.has_passcode && <input type="password" autoComplete="current-password" placeholder="Current passcode" value={pc.current} onChange={(e) => setPc({ ...pc, current: e.target.value })} />}
            <input type="password" autoComplete="new-password" placeholder={p.has_passcode ? "New passcode" : "Choose a passcode (4+ characters)"} value={pc.next} onChange={(e) => setPc({ ...pc, next: e.target.value })} />
            <input type="password" autoComplete="new-password" placeholder="New passcode again" value={pc.again} onChange={(e) => setPc({ ...pc, again: e.target.value })} />
            <div className="row">
              <button className="btn primary" disabled={!pc.next} onClick={() => savePasscode()}>{p.has_passcode ? "Change passcode" : "Set passcode"}</button>
              {p.has_passcode && <button className="btn danger" disabled={!pc.current} onClick={() => savePasscode(true)}>Remove passcode</button>}
            </div>
          </div>
        </div>
      )}

      <div className="card">
        <h3>When the app starts</h3>
        <label className="row" style={{ marginTop: 8 }}>
          <input type="checkbox" checked={session.ask_on_launch} onChange={async (e) => { try { setSession(await api.setLaunchPref(e.target.checked)); } catch (er) { toast(errText(er), "err"); } }} />
          Ask which profile to use every time (otherwise it reopens the last one, unless that one has a passcode)
        </label>
      </div>

      <div className="card" data-testid="wifi-card">
        <h3>Move to another device over Wi-Fi</h3>
        <p className="hint">Send {p ? "this profile" : "the guest space"} to your phone or computer over your home Wi-Fi (or receive one), without copying a file. It is off until you open it, goes straight from device to device and is encrypted.</p>
        <button className="btn" data-testid="wifi-open" onClick={() => setModal("wifi")}>Wi-Fi transfer…</button>
      </div>

      <div className="card">
        <h3>Your data</h3>
        <p className="hint">Everything in {p ? "this profile" : "the guest space"}: characters, dorms, chats and messages, their images, GIFs, videos and 3D models, and your settings. API keys and passcodes are never saved to a file.</p>
        <div className="row" style={{ marginTop: 10 }}>
          <button className="btn" onClick={() => setModal("export")}>Save a backup copy…</button>
          <button className="btn" onClick={() => setModal("eject")}>Eject {p ? "profile" : "guest data"}…</button>
          <button className="btn danger" onClick={() => setModal("delete")}>Delete {p ? "profile" : "guest data"}…</button>
        </div>
        <p className="hint" style={{ marginTop: 10 }}><b>Eject</b> saves everything to a file, then takes it off this device. It isn't a delete: import the file from the profile screen, here or on another device, and it all comes back.</p>
      </div>

      {modal === "wifi" && <TransferDialog profileName={p ? p.display_name || p.handle : "the guest space"} hasPasscode={!!p?.has_passcode} onClose={() => setModal(null)} />}
      {modal === "claim" && <CreateProfileModal claim onClose={() => setModal(null)} onDone={(st) => { setModal(null); setSession(st); }} />}
      {(modal === "export" || modal === "eject") && <ExportFlow eject={modal === "eject"} label={p ? p.handle : "guest data"} onClose={() => setModal(null)} onEjected={(st) => { setModal(null); setSession(st); }} />}
      {modal === "delete" && <DeleteFlow expected={p ? p.handle : "guest"} onClose={() => setModal(null)} onDeleted={(st) => { setModal(null); setSession(st); }} />}
    </div>
  );
}

/** Save a verified copy to a file; for Eject, then remove the profile once the user confirms they have it. */
function ExportFlow({ eject, label, onClose, onEjected }: { eject: boolean; label: string; onClose: () => void; onEjected: (s: SessionState) => void }) {
  const toast = useToast();
  const [info, setInfo] = useState<ExportInfo | null>(null);
  const [saved, setSaved] = useState<{ path: string; verified: boolean } | null>(null);
  const [sure, setSure] = useState(false);
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState("");

  const save = async () => {
    setBusy(true); setErr("");
    try {
      const i = await api.prepareExport();
      setInfo(i);
      const r = await saveExportFile(i);
      if (r) setSaved(r);
    } catch (e) { setErr(errText(e)); } finally { setBusy(false); }
  };
  const remove = async () => {
    if (!info) return;
    setBusy(true); setErr("");
    try { const st = await api.ejectProfile(info.token); toast(`${label} was ejected. Import ${info.file_name} to bring it back.`, "ok"); onEjected(st); } catch (e) { setErr(errText(e)); setBusy(false); }
  };

  return (
    <Modal title={eject ? "Eject" : "Save a backup copy"} onClose={onClose}>
      {!saved ? (
        <div style={{ display: "grid", gap: 10 }}>
          {eject ? (
            <>
              <p style={{ margin: 0 }}>Eject takes <b>{label}</b> off this device. First it saves everything to a file.</p>
              <p style={{ margin: 0 }}>This is <b>not a delete</b>. Import the file from the profile screen, on this device or another, and it comes back. Without the file, it can't.</p>
            </>
          ) : (
            <p style={{ margin: 0 }}>Saves a copy of <b>{label}</b> to a file you choose. Nothing is removed.</p>
          )}
          <p className="hint" style={{ margin: 0 }}>The file is <b>not encrypted</b>, so keep it somewhere safe. API keys and your passcode are not saved in it.</p>
          {err && <div className="hint" style={{ color: "var(--danger)" }} role="alert">{err}</div>}
          <div className="row"><button className="btn primary" disabled={busy} onClick={save}>{busy ? "Saving…" : "Save my data"}</button><button className="btn" onClick={onClose}>Cancel</button></div>
        </div>
      ) : (
        <div style={{ display: "grid", gap: 10 }}>
          <p style={{ margin: 0 }}><b>{info?.file_name}</b> was saved to <span style={{ wordBreak: "break-all" }}>{saved.path}</span>.</p>
          {info && <p className="hint" style={{ margin: 0 }}>{summary(info)}</p>}
          {info && info.withheld_rooms.length > 0 && (
            <p className="hint" role="note" data-testid="withheld-rooms" style={{ margin: 0, color: eject ? "var(--danger)" : undefined }}>
              The 3D model of {info.withheld_rooms.map((n) => `“${n}”`).join(", ")} is not marked as shareable, so it is <b>not in this file</b>
              {eject ? <> and it <b>will be removed from this device</b> if you eject. Keep your own copy of the original file; you can import it again into the room.</> : ". The rooms themselves are in the file. Mark a model as shareable in its room's settings if the seller allows it."}
            </p>
          )}
          {info && info.withheld_items.length > 0 && (
            <p className="hint" role="note" data-testid="withheld-items" style={{ margin: 0, color: eject ? "var(--danger)" : undefined }}>
              {info.withheld_items.length} decoration{info.withheld_items.length === 1 ? " is" : "s are"} not marked as shareable ({info.withheld_items.slice(0, 5).map((n) => `“${n}”`).join(", ")}{info.withheld_items.length > 5 ? ", …" : ""}), so {info.withheld_items.length === 1 ? "it is" : "they are"} <b>not in this file</b>
              {eject ? <> and will be <b>removed from this device</b> if you eject. Keep your own copy of the originals; you can import them again.</> : ". Mark one as shareable on the Decorations page if the seller allows it."}
            </p>
          )}
          {saved.verified
            ? <p className="hint" style={{ margin: 0 }}>✓ The saved file was read back and matches.</p>
            : <p className="hint" style={{ margin: 0, color: eject ? "var(--danger)" : undefined }}>This location couldn't be double-checked. {eject ? "Nothing will be removed. Save it somewhere else." : "Look for the file to be sure it's there."}</p>}
          {eject && saved.verified && (
            <>
              <label className="row"><input type="checkbox" checked={sure} onChange={(e) => setSure(e.target.checked)} /> I have the file and I know where it is.</label>
              {err && <div className="hint" style={{ color: "var(--danger)" }} role="alert">{err}</div>}
              <div className="row"><button className="btn danger" disabled={!sure || busy} onClick={remove}>{busy ? "Removing…" : "Remove from this device"}</button><button className="btn" onClick={onClose}>Keep it here</button></div>
            </>
          )}
          {(!eject || !saved.verified) && <div className="row"><button className="btn primary" onClick={onClose}>Done</button></div>}
        </div>
      )}
    </Modal>
  );
}

function DeleteFlow({ expected, onClose, onDeleted }: { expected: string; onClose: () => void; onDeleted: (s: SessionState) => void }) {
  const [typed, setTyped] = useState("");
  const [err, setErr] = useState("");
  return (
    <Modal title="Delete permanently" onClose={onClose}>
      <div style={{ display: "grid", gap: 10 }}>
        <p style={{ margin: 0 }}>This erases everything in <b>{expected}</b> and can't be undone. If you might want it back, use <b>Eject</b> instead, which saves a file first.</p>
        <label>Type <b>{expected}</b> to confirm<input type="text" value={typed} onChange={(e) => setTyped(e.target.value)} /></label>
        {err && <div className="hint" style={{ color: "var(--danger)" }} role="alert">{err}</div>}
        <div className="row">
          <button className="btn danger" disabled={typed.trim().toLowerCase() !== expected.toLowerCase()} onClick={async () => { try { onDeleted(await api.deleteProfile(typed)); } catch (e) { setErr(errText(e)); } }}>Delete everything</button>
          <button className="btn" onClick={onClose}>Cancel</button>
        </div>
      </div>
    </Modal>
  );
}
