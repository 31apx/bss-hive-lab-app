import { useEffect, useRef, useState } from 'react';
import { api, useApp, type J } from './core';
import { Dialog, Note } from './ui';
/** Opens the update window from anywhere, also from the Mac menu. */
export const openUpdate = () => dispatchEvent(new Event('hive-update'));
const list = (a: string[]) => a.length < 2 ? a.join('') : a.slice(0, -1).join(', ') + ' and ' + a[a.length - 1];
type Step = 'look' | 'ready' | 'none' | 'work' | 'bye';
export function Update() {
  const { state, toast, jobs } = useApp(); const [open, setOpen] = useState(false); const [step, setStep] = useState<Step>('look'); const [info, setInfo] = useState<J>(null); const [err, setErr] = useState(''); const file = useRef<HTMLInputElement>(null); const now = useRef<Step>('look'); now.current = step; const busy = Object.values(jobs).some(j => j.status === 'running');
  const look = async () => { setStep('look'); setErr(''); try { const v = await api('GET', 'update'); setInfo(v); setStep(v.found && !v.problem ? 'ready' : 'none'); } catch (e: J) { setErr(e.message); setStep('none'); } };
  useEffect(() => { const f = () => { setOpen(true); if (now.current !== 'work' && now.current !== 'bye') look(); }; addEventListener('hive-update', f); return () => removeEventListener('hive-update', f); }, []);
  const told = useRef(false); useEffect(() => { if (told.current) return; told.current = true; api('POST', 'update/result', {}).then(r => { if (r?.error) toast('The update did not work. ' + r.error, true); else if (r) toast(`Updated to version ${r.version}`); }).catch(() => {}); }, []);
  const install = async (chosen: boolean, f?: File) => { const back = step; setStep('work'); setErr(''); try {
    if (f) { const r = await fetch('/api/update/file', { method: 'POST', headers: { 'Content-Type': 'application/octet-stream' }, body: f }); if (!r.ok) throw new Error((await r.json().catch(() => null))?.error || 'The file could not be read.'); }
    await api('POST', 'update', { chosen }); setStep('bye'); setTimeout(() => { window.close(); }, 400);
  } catch (e: J) { setErr(e.message); setStep(back); } };
  const v = info?.found?.version; const fixed = step === 'work' || step === 'bye';
  return <Dialog open={open} close={() => setOpen(false)} title="Update">
    {step === 'look' && <p role="status">Looking for a newer version. If your computer asks to open Desktop or Downloads, allow it.</p>}
    {step === 'ready' && <><p><b>Version {v} is ready.</b> You have {state.version}. {info.found.online ? 'It comes from the download page of the app on GitHub.' : `It was found in ${info.found.folder}.`}</p><p className="dim">The app closes, updates and opens again. Your hives, account and results stay.{busy && ' The simulation that is running now will stop.'}</p></>}
    {step === 'none' && info && !info.problem && <><p><b>No newer version found.</b> You have {state.version}.</p><p className="dim">{info.offline ? 'The app looked on this computer' : 'The app looked on its download page on GitHub and on this computer'}, in Downloads, on the Desktop, and in a BSS Hive Lab folder there.</p>{info.offline && <Note kind="warn">The download page could not be reached, so there may be a newer version. Check your internet connection and look again, or choose the file yourself.</Note>}{info.blocked.length > 0 && <Note kind="warn">The app was not allowed to look in {list([...new Set<string>(info.blocked)])}. Choose the file yourself instead.</Note>}</>}
    {step === 'none' && info?.problem && <Note kind="warn">{info.problem}</Note>}
    {step === 'work' && <p role="status">Getting, checking and preparing the new version. This can take a minute.</p>}
    {step === 'bye' && <p role="status">The app now closes and opens again by itself. If this page stays open, you can close it.</p>}
    {err && <Note kind="warn">{err}</Note>}
    {!fixed && step !== 'look' && !info?.problem && <div className="row wrap">{step === 'ready' ? <button className="primary" onClick={() => install(false)}>Update and restart</button> : <button onClick={look}>Look again</button>}<button onClick={() => file.current?.click()}>Choose a file</button></div>}
    <input ref={file} type="file" accept=".dmg,.zip" hidden onChange={e => { const f = e.target.files?.[0]; e.target.value = ''; if (f) install(true, f); }} />
  </Dialog>;
}
