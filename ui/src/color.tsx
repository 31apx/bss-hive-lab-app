import { useApp, nice, type J, type Layout } from './core';
import { Tag } from './ui';
export const HIVE_COLORS: { id: string; name: string; hex: string; text: string }[] = [
  { id: 'blue', name: 'Blue', hex: '#4a90ff', text: 'Buoyant, Tadpole and Diamond Bees, balloons and bubbles' },
  { id: 'red', name: 'Red', hex: '#ef5350', text: 'Precise and Spicy Bees, flames and critical hits' },
  { id: 'white', name: 'White', hex: '#e8e2cf', text: 'Vector Bees, marks, Triangulate and goo' },
  { id: 'mixed', name: 'Mixed', hex: 'linear-gradient(135deg,#4a90ff 0 33%,#e8e2cf 33% 66%,#ef5350 66%)', text: 'No main color yet, common in the early game' }];
export const colorName = (c?: string) => HIVE_COLORS.find(x => x.id === c)?.name || '';
export const colorOf = (db: J, bee: string) => { const c = db.bees.find((b: J) => b.id === bee)?.color; return c === 'red' || c === 'blue' ? c : 'white'; };
/** What the bees suggest. It is only offered, never chosen for you. */
export function guess(db: J, l?: Layout): { id: string; n: Record<string, number>; all: number } {
  const n: Record<string, number> = { blue: 0, red: 0, white: 0 }; const s = (l?.slots || []).filter(x => x.bee); s.forEach(x => { n[colorOf(db, x.bee!)]++; }); const all = s.length; const v = s.filter(x => x.bee === 'vector').length;
  const id = !all ? '' : n.blue >= all * 0.4 && n.blue > n.red * 1.5 ? 'blue' : n.red >= all * 0.35 && n.red > n.blue * 1.5 ? 'red' : v >= all * 0.2 ? 'white' : 'mixed'; return { id, n, all };
}
export function ColorPick({ value, onChange, hive }: { value?: string; onChange: (c: string) => void; hive?: Layout }) {
  const { db } = useApp(); const g = guess(db, hive);
  return <><div className="hue" role="radiogroup" aria-label="Hive color">{HIVE_COLORS.map(c => <button key={c.id} role="radio" aria-checked={value === c.id} onClick={() => onChange(c.id)}><i style={{ background: c.hex }} aria-hidden="true" /><span><b>{c.name}{g.id === c.id && !value && <Tag c="info">Looks like yours</Tag>}</b><small>{c.text}</small></span></button>)}</div>
    {g.all > 0 && <p className="dim small">Your hive now: {(['blue', 'white', 'red'] as const).filter(k => g.n[k]).map(k => `${g.n[k]} ${k === 'white' ? 'colorless' : k}`).join(', ')}.</p>}</>;
}
/** Which guides name a combo for this color. Opinions of players, not a measurement. */
export const guideTag = (combo: J, color: string) => { const g = combo?.guides || {}; return g[color] === 'pick' || g.any === 'pick' ? 'pick' : g[color] === 'list' ? 'list' : ''; };
export const fieldNote = (db: J, p: J) => { const f = db.fields.find((x: J) => x.id === p.field); const c = p.color; if (!f || !c || c === 'mixed') return ''; const m = f.main_color; const share = f.colors?.[c] || 0; return share < 0.3 ? `Your hive is ${c}, but ${f.name} is mostly ${nice(m).toLowerCase()}. A ${c} hive earns most in a ${c} field.` : ''; };
