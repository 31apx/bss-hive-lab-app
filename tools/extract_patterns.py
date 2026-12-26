#!/usr/bin/env python3
"""Turns gather patterns of your local macro into walking shapes in studs (data/patterns.json).
Read-only: the pattern files run against a fake keyboard with no imports or file access. Usage: extract_patterns.py <macro folder>"""
import json, math, os, sys
base=sys.argv[1]; out=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','data','patterns.json')
class KB:
    def __init__(s): s.p=[(0.0,0.0)]; s.rot=0
    def _go(s,keys,studs):
        x=sum({'d':1,'a':-1}.get(k,0) for k in keys); y=sum({'w':-1,'s':1}.get(k,0) for k in keys); n=math.hypot(x,y) or 1
        a=math.radians(45*s.rot); x,y=x/n,y/n; dx=x*math.cos(a)-y*math.sin(a); dy=x*math.sin(a)+y*math.cos(a); q=s.p[-1]; s.p.append((q[0]+dx*studs,q[1]+dy*studs))
    def walk(s,k,t,*a,**k2): s._go([k],28*t)
    def multiWalk(s,ks,t,*a,**k2): s._go(ks,28*t)
    def tileWalk(s,k,n,*a,**k2): s._go([k],4*n)
    def multiTileWalk(s,ks,n,*a,**k2): s._go(ks,4*n)
    def press(s,k,*a): s.rot+={'.':1,',':-1}.get(k,0)
    slowPress=press
class Me: pass
res={}
for name in ['skillet','snake','cornerxe_lol','e_lol','squares','spiral','xsnake','supercat']:
    f=os.path.join(base,'settings/patterns',name+'.py')
    if not os.path.exists(f): continue
    code=open(f).read()
    for word in ['xs','s','m','l','xl']:
        me=Me(); me.keyboard=KB(); mult={'xs':.25,'s':.5,'m':1,'l':1.5,'xl':2}[word]
        env={'__builtins__':{'range':range,'len':len,'int':int,'float':float,'abs':abs,'min':min,'max':max},'self':me,'sizeword':word,'size':mult,'width':1,'sleep':lambda *a:None,'math':math,
             'rotup':'^','rotdown':'v','rotleft':',','rotright':'.','fwdkey':'w','backkey':'s','leftkey':'a','rightkey':'d','tcfbkey':'w','afcfbkey':'s','tclrkey':'a','afclrkey':'d'}
        try: exec(code,env)
        except Exception as e: print('skip',name,word,type(e).__name__,e); continue
        p=me.keyboard.p; xs=[a for a,_ in p]; ys=[b for _,b in p]; cx=(max(xs)+min(xs))/2; cy=(max(ys)+min(ys))/2
        res[f'{name}:{word}']=[[round(a-cx,2),round(b-cy,2)] for a,b in p]
        L=sum(math.dist(p[i],p[i+1]) for i in range(len(p)-1))
        if word in('s','m'): print(f'{name}:{word} points {len(p)} size {max(xs)-min(xs):.0f}x{max(ys)-min(ys):.0f} studs, loop {L:.0f} studs')
res['stationary:m']=[[0,0],[0.1,0]]
json.dump(res,open(out,'w')); print(len(res),'shapes')
