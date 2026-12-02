import { useEffect, useRef, useState } from "react";
import { api, displayName, type Character, type ChatTransform, type Transform } from "../api";
import { errText } from "../lib/util";
import { useToast } from "./ui";

/** The 🦋 button beside the message box: pick who to transform and what into (a saved Transform, or a new description), or change them back. Same as typing /transform. */
export default function TransformPicker({ chatId, members, worn, disabled, onChanged, onManage }: {
  chatId: number; members: Character[]; worn: ChatTransform[]; disabled?: boolean; onChanged: () => void; onManage: () => void;
}) {
  const toast = useToast();
  const [open, setOpen] = useState(false);
  const [list, setList] = useState<Transform[] | null>(null);
  const [who, setWho] = useState("");
  const [desc, setDesc] = useState("");
  const box = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    if (!open) return;
    api.listTransforms().then(setList).catch(() => setList([]));
    const f = (e: MouseEvent) => { if (box.current && !box.current.contains(e.target as Node)) setOpen(false); };
    const k = (e: KeyboardEvent) => { if (e.key === "Escape") setOpen(false); };
    window.addEventListener("mousedown", f); window.addEventListener("keydown", k);
    return () => { window.removeEventListener("mousedown", f); window.removeEventListener("keydown", k); };
  }, [open]);
  const target = members.find((m) => m.id === who) ?? members[0];
  const now = target ? worn.find((w) => w.character_id === target.id) : undefined;
  const run = async (p: Promise<{ message: string }>) => {
    try { const r = await p; toast(r.message, "ok"); onChanged(); setOpen(false); setDesc(""); } catch (e) { toast(errText(e), "err"); }
  };
  return (
    <span ref={box} style={{ position: "relative", display: "inline-flex" }}>
      <button type="button" className="btn" aria-label="Transform" aria-expanded={open} data-testid="transform-button" title="Transform a character" disabled={disabled || members.length === 0} onClick={() => setOpen((o) => !o)}>🦋</button>
      {open && target && (
        <div className="emoji-picker transform-picker" role="dialog" aria-label="Transform a character" data-testid="transform-picker">
          {members.length > 1 && (
            <label className="field" style={{ margin: "0 0 8px" }}><span>Who</span>
              <select value={target.id} aria-label="Who to transform" data-testid="transform-who" onChange={(e) => setWho(e.target.value)}>
                {members.map((m) => <option key={m.id} value={m.id}>{displayName(m)}{worn.some((w) => w.character_id === m.id) ? " 🦋" : ""}</option>)}
              </select></label>
          )}
          <b>{displayName(target)} turns into…</b>
          {list === null ? <p className="fine">Loading…</p> : list.length === 0 ? <p className="fine" data-testid="transform-picker-empty">No saved Transforms yet. Describe one below, or make some on the Transform page.</p> : (
            <div className="transform-picks">
              {list.map((t) => (
                <button key={t.id} type="button" className={`transform-pick${now?.transform_id === t.id ? " on" : ""}`} data-pick-transform={t.name} title={t.description} onClick={() => void run(api.wearTransform(chatId, target.id, t.id, null))}>
                  <b>{t.name}</b><small>{t.mode === "become" ? "becomes someone else" : "stays themselves"}</small>
                </button>
              ))}
            </div>
          )}
          <label className="field" style={{ margin: "8px 0 0" }}><span>…or describe something new</span>
            <textarea rows={2} value={desc} maxLength={4000} placeholder="e.g. a tiny dragon with a sparkly temper" aria-label="Describe who they turn into" data-testid="transform-custom"
              onChange={(e) => setDesc(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter" && !e.shiftKey && desc.trim()) { e.preventDefault(); void run(api.wearTransform(chatId, target.id, null, desc)); } }} /></label>
          <div className="row" style={{ gap: 8, marginTop: 8, flexWrap: "wrap" }}>
            <button className="btn primary sm" disabled={!desc.trim()} data-testid="transform-custom-apply" onClick={() => void run(api.wearTransform(chatId, target.id, null, desc))}>Transform</button>
            {now && <button className="btn sm" data-testid="transform-revert" onClick={() => void run(api.clearChatTransform(chatId, target.id).then(() => ({ message: `${displayName(target)} is themselves again.` })))}>Change back</button>}
            <button className="btn ghost sm" onClick={() => { setOpen(false); onManage(); }}>Make or edit Transforms…</button>
          </div>
        </div>
      )}
    </span>
  );
}
