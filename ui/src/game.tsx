import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useApp, api, clone, download, nice, num, reads, type J } from './core';
import { Card, Note, Tag, Icon } from './ui';
import { setPassive, setTier, statName, STAR } from './account';
import { blob64, clipboard } from './scan';
const native = (): J => (window as J).webkit?.messageHandlers?.hive;
/** The Mac window answers directly. On Windows the local server reads the game, and is asked how far it is until it is done. */
const ask = async (op: string, more: J = {}): Promise<J> => {
  if (native()) return native().postMessage({ game: op, ...more }); const v = await api('POST', 'game', { game: op, ...more }); if (op !== 'read') return v;
  for (;;) { await new Promise(r => setTimeout(r, 400)); const r = await api('POST', 'game', { game: 'result' }); if (!r.busy) return r; dispatchEvent(new CustomEvent('hive-read', { detail: { text: r.text, done: r.done } })); }
};
export const canRead = () => !!native() || reads.game;
/** An amulet that was read shows all its lines, so older lines of it that are gone now are taken out. Without this a new amulet would be added to the old one. */
export function clear(q: J, all: J[], got: J[]) {
  const has = (kind: string, ok: (f: J) => boolean) => all.some(f => f.kind === kind && ok(f));
  if (got.some(f => f.kind === 'tier')) { q.amulet_mods = q.amulet_mods.filter((m: J) => !m.text.startsWith('Star: ') || has('roll', f => f.value.stat === m.stat)); [...q.passives].forEach((p: string) => { if (!has('passive', f => f.key === p)) setPassive(q, p, false); }); }
  q.extra_mods = (q.extra_mods || []).filter((m: J) => !has('extra', f => f.value.text === m.text) || has('extra', f => f.value.text === m.text && f.value.stat === m.stat));
}
/** Puts one line of the reading into the account. */
export function put(db: J, q: J, f: J) {
  const k = f.key, v = f.value; const line = (l: J[], text: string) => { const o = l.find((m: J) => m.text.startsWith(text) && m.stat === v.stat && (text === 'Star: ' || m.text === text)); const n = { text: text === 'Star: ' ? `Star: ${statName(v.stat)}` : text, stat: v.stat, op: v.op, v: v.v, known: true }; if (o) Object.assign(o, n); else l.push(n); };
  switch (f.kind) {
    case 'stack': if (k === 'blessing') q.start.blessing = v; else q[k] = v; break;
    case 'nectar': q.nectar_hours[k] = v; break;
    case 'buff': q.buffs = [...new Set([...(q.buffs || []), k])]; break;
    case 'tier': setTier(db, q, v); break;
    case 'passive': setPassive(q, k, true); break;
    case 'roll': line(q.amulet_mods, 'Star: '); break;
    case 'extra': line(q.extra_mods = q.extra_mods || [], v.text); break;
    case 'gear': q.gear[k] = v; if (v === 'bubble-mask') q.owns_bubble_mask = true; break;
    case 'resource': q.resources[k] = v; break;
    case 'sprinkler': { const s = db.starter.sprinklers.find((x: J) => x.id === v); if (s) { const { id: _i, name: _n, ...x } = s; q.sprinkler = x; } break; }
    case 'movespeed': q.movespeed = v; break;
    case 'capacity': q.observed = { ...(q.observed || {}), capacity: v }; break;
  }
}
/** What the account says now, for the same line. */
function before(db: J, q: J, f: J): string {
  const g = (id: string) => db.gear.find((x: J) => x.id === id)?.name || 'None'; const m = (l: J[], ok: (x: J) => boolean) => { const o = (l || []).find(ok); return o ? (o.op === 'pct' ? `+${+(o.v * 100).toFixed(2)}%` : o.op === 'mult' ? `x${o.v}` : `+${o.v}`) : 'None'; };
  switch (f.kind) {
    case 'stack': return String(f.key === 'blessing' ? q.start.blessing : q[f.key]); case 'nectar': return `${q.nectar_hours[f.key]} hours`; case 'buff': return (q.buffs || []).includes(f.key) ? 'On' : 'Off'; case 'tier': return STAR.find(t => q.amulet_mods.some((x: J) => x.text.startsWith(`${t} Star Amulet:`))) || 'None'; case 'passive': return q.passives.includes(f.key) ? 'On' : 'Off';
    case 'roll': return m(q.amulet_mods, x => x.text.startsWith('Star: ') && x.stat === f.value.stat); case 'extra': return m(q.extra_mods, x => x.text === f.value.text && x.stat === f.value.stat); case 'gear': return g(q.gear[f.key]); case 'guard': return q.gear.guards.map(g).join(', ') || 'None'; case 'resource': return num(q.resources[f.key]);
    case 'sprinkler': return db.starter.sprinklers.find((x: J) => x.radius === q.sprinkler.radius && x.power === q.sprinkler.power && x.interval === q.sprinkler.interval)?.name || 'Custom'; case 'movespeed': return String(q.movespeed); case 'capacity': return q.observed?.capacity ? num(q.observed.capacity) : 'Not known'; } return '';
}
const GROUPS: [string, string[]][] = [['Gear', ['gear', 'guard', 'sprinkler', 'movespeed', 'capacity']], ['Star Amulet and other amulets', ['tier', 'passive', 'roll', 'extra']], ['Buffs, stacks and nectar', ['buff', 'stack', 'nectar']], ['Items you can spend', ['resource']]];
/** Asks the app to look at the game, then shows what it read. `use` gets the changed account and, if there is one, the picture of the hive. */
export function ReadGame({ p, use, close }: { p: J; use: (p: J, hive: Blob | null) => void; close: () => void }) {
  const { db } = useApp(); const [st, setSt] = useState<J>(null); const [now, setNow] = useState<{ text: string; done: number } | null>(null); const [out, setOut] = useState<J>(null); const [res, setRes] = useState<J>(null); const [on, setOn] = useState<Record<number, boolean>>({}); const [err, setErr] = useState(''); const [busy, setBusy] = useState(false); const file = useRef<HTMLInputElement>(null); const alive = useRef(true);
  const words = useMemo(() => [...db.gear.map((g: J) => g.name), ...db.buffs.map((b: J) => b.name), ...db.starter.sprinklers.map((s: J) => s.name), ...db.reader.words], [db]);
  useEffect(() => { alive.current = true; if (!canRead()) return; const look = () => ask('status').then(s => { if (alive.current) setSt(s); }).catch(() => {}); look(); const i = setInterval(look, 1500); const h = (e: Event) => setNow((e as CustomEvent).detail); addEventListener('hive-read', h); return () => { alive.current = false; clearInterval(i); removeEventListener('hive-read', h); }; }, []);
  const show = useCallback(async (o: J) => { const r = await api('POST', 'read', { pages: o.pages }); setOut(o); setRes(r); setOn(Object.fromEntries(r.found.map((f: J, i: number) => [i, f.sure]))); }, []);
  const run = async () => { setErr(''); setBusy(true); setNow({ text: 'Starting', done: 0 }); try { const o = await ask('read', { places: db.reader.places, words }); if (o.error) throw new Error(o.error); if (o.stopped && !o.pages?.length) setErr(o.stopped); else await show(o); } catch (e: J) { setErr(e?.message || String(e)); } setNow(null); setBusy(false); };
  // reading starts by itself; macOS is asked only for what is missing, once each
  const [go, setGo] = useState(true); const asked = useRef(''); const need = !st || !st.installed ? '' : !st.screen ? 'Screen Recording' : !st.control ? 'Accessibility' : '';
  useEffect(() => { if (!go || !st?.installed || busy) return; if (!need) { setGo(false); run(); } else if (asked.current !== need) { asked.current = need; ask('allow').then(setSt).catch(() => {}); } }, [go, st, need, busy]);
  const again = () => { asked.current = ''; setErr(''); setRes(null); setOut(null); setGo(true); };
  const picture = async (b: Blob) => { setErr(''); setBusy(true); try { const d = new Uint8Array(await b.arrayBuffer()); let s = ''; for (let i = 0; i < d.length; i += 32768) s += String.fromCharCode(...d.subarray(i, i + 32768)); const r = await ask('text', { png: btoa(s), words }); if (!r.lines.length) throw new Error('No text was found in this picture.'); await show({ pages: [...(out?.pages || []), { kind: 'picture', lines: r.lines }], notes: out?.notes || [], hive: out?.hive }); } catch (e: J) { setErr(e?.message || String(e)); } setBusy(false); };
  const paste = async () => { try { await picture(await clipboard()); } catch (e: J) { setErr(e.message); } };
  const finish = () => { const q = clone(p); const got = res.found.filter((_: J, i: number) => on[i]); clear(q, res.found, got); got.filter((f: J) => f.kind !== 'guard').sort((a: J, b: J) => (a.kind === 'tier' ? 0 : 1) - (b.kind === 'tier' ? 0 : 1)).forEach((f: J) => put(db, q, f)); const g = got.filter((f: J) => f.kind === 'guard').map((f: J) => f.value); if (g.length) q.gear.guards = g.slice(0, 2); if (res.stats.length) q.game_stats = res.stats; use(q, out?.hive ? blob64(out.hive) : null); };
  const pics = <><button disabled={busy} onClick={() => file.current?.click()}>Choose a picture of a menu</button><button disabled={busy} onClick={paste}>Paste one</button><input ref={file} type="file" accept="image/*" hidden onChange={e => { const f = e.target.files?.[0]; if (f) picture(f); e.target.value = ''; }} /></>;
  if (!canRead()) return <Card title="Let the app read your account" right={<button onClick={close}>Back</button>}><Note>This works only in the Mac and Windows apps. Here you can still scan a picture of your hive, and type in the rest.</Note></Card>;
  if (res) { const guards = res.found.filter((f: J, i: number) => f.kind === 'guard' && on[i]).length; const n = Object.values(on).filter(Boolean).length; return <div className="stack"><Card title={res.found.length ? `Found ${res.found.length} things. Check them` : 'Nothing could be used'} sub="Only ticked lines go into your account. Nothing is saved yet." right={<button onClick={close}>Cancel</button>}>
    {out.stopped && <Note kind="warn"><b>{out.stopped}</b> This is what was read before that.</Note>}{GROUPS.map(([t, kinds]) => { const l = res.found.map((f: J, i: number) => ({ f, i })).filter((x: J) => kinds.includes(x.f.kind)); return l.length > 0 && <div key={t}><h3>{t}</h3><table className="edit read"><tbody>{l.map(({ f, i }: J) => { const old = before(db, p, f); return <tr key={i}><td><label className="check"><input type="checkbox" checked={!!on[i]} onChange={e => setOn({ ...on, [i]: e.target.checked })} /> {f.label}</label></td><td className="dim">{old}</td><td>→</td><td><b>{f.show}</b> {!f.sure && <Tag c="warning">Check this</Tag>}<small className="block dim">Read: {f.seen}</small></td></tr>; })}</tbody></table></div>; })}
    {guards > 2 && <Note kind="warn">You can wear two Guards. Untick the ones you do not wear.</Note>}{[...res.ask, ...(out.notes || [])].map((t: string) => <Note key={t}>{t}</Note>)}{err && <Note kind="warn">{err}</Note>}
    <div className="actions gap"><button className="primary" disabled={guards > 2 || (!n && !out.hive && !res.stats.length)} onClick={finish}>{n ? `Use ${n} ticked line${n > 1 ? 's' : ''}` : 'Go on'}{out.hive ? ' and read the hive' : ''}</button><button disabled={busy} onClick={again}>Read again</button>{pics}</div></Card>
    <details className="card"><summary>Everything the app read</summary><p className="dim small">Use this to see why something is missing. <button className="link" onClick={() => download('hive-lab-reading.json', { pages: out.pages, notes: out.notes })}>Save it to a file</button></p>{out.pages.map((g: J, i: number) => <div key={i}><h3>{nice(g.kind)}</h3><p className="small">{g.lines.map((l: J) => l.t).join(' · ')}</p></div>)}</details></div>; }
  if (st && !st.installed) return <Card title="Read my account" right={<button onClick={close}>Back</button>}><Note kind="warn">Roblox is not installed on this computer.</Note></Card>;
  if (err) return <Card title="Read my account" right={<button onClick={close}>Back</button>}><Note kind="warn">{err}</Note><div className="actions"><button className="primary" onClick={again}><Icon n="play" /> Read my account</button></div></Card>;
  if (go && need) return <Card title={`Allow ${need}`} sub={need === 'Accessibility' ? 'So the app can put Roblox in full screen, point and scroll.' : 'So the app can see the Roblox window.'} right={<button onClick={close}>Cancel</button>}><p>Switch on BSS Hive Lab in System Settings. The app goes on by itself after that.</p><div className="actions"><button onClick={() => ask('settings')}>Open System Settings</button></div></Card>;
  return <Card title="Reading your account"><div className="progress" role="status"><div className="row"><b>{now?.text || 'Starting'}</b><button className="ghost" onClick={() => ask('stop')}>Stop</button></div><div className="bar"><i style={{ width: `${(now?.done || 0) * 100}%` }} /></div></div></Card>;
}
