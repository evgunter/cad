import glob,collections,unicodedata as U,sys,random
from lib import ask
from fontTools.ttLib import TTFont
from concurrent.futures import ThreadPoolExecutor
fs=sorted(set(glob.glob('ext/**/*.?tf',recursive=True)+glob.glob('/usr/share/fonts/**/*.?tf',recursive=True)))
def keep(f):
    b=f.split('/')[-1]
    return not any(x in b for x in ('Condensed','Semi','Extra','Black','Medium','Light','Thin','Slanted')) and ('Bold' not in b or 'noto' not in f)
fs=[f for f in fs if keep(f)]
allc=[chr(c) for c in range(0xa0,0x30000) if U.decomposition(chr(c)) and not U.decomposition(chr(c)).startswith('<')]
def nulls(t):
    out=set()
    if 'GSUB' not in t or not t['GSUB'].table.LookupList: return out
    for l in t['GSUB'].table.LookupList.Lookup:
        for s in l.SubTable:
            s=getattr(s,'ExtSubTable',s)
            if s.LookupType==2: out|={g for g,o in s.mapping.items() if not o}
    return out
def one(f):
    try:
        t=TTFont(f,lazy=True); cm=t.getBestCmap() or {}
    except Exception as e: return f,[],[],set(),[]
    try: n=nulls(t)
    except Exception: n=set()
    dec=[c for c in allc if ord(c) not in cm and all(ord(x) in cm for x in U.normalize('NFD',c))]
    random.seed(2); dec=random.sample(dec,min(300,len(dec)))
    inv={}
    for c,g in cm.items(): inv.setdefault(g,chr(c))
    nl=[inv[g] for g in n if g in inv][:5]
    texts=dec+[x+c for c in nl for x in ('',' ','a ')]
    al=[c for c in cm if U.category(chr(c))[0] in 'LMNPS' and not 0xe000<=c<0xf900]; al=random.sample(al,min(500,len(al)))
    texts2=[chr(c) for c in al]
    r=ask([(f,x) for x in texts+texts2],1500)
    return f,texts+texts2,r,n,dec
tot=collections.Counter(); leaves=collections.defaultdict(list); lost=[]
with ThreadPoolExecutor(3) as ex:
    for f,ts,rs,n,dec in ex.map(one,fs):
        b=f.split('/')[-1]
        if n: print('NULL rule',b,sorted(n)[:6])
        for t,r in zip(ts,rs):
            if 'err' in r:
                k=r['err'].split(' ')[0].split('(')[0]; tot[k]+=1
                if k in('LeavesNothing','NumberDoesNotFit','Capped','Broken','Trapped','LibraryLimit','NoOutline'): leaves[(k,ascii(t),U.name(t[-1],'?'))].append(b)
            else:
                tot['ok']+=1
                bl=[g for g in r['glyphs'] if not g[4] and t.encode()[g[1][0]:g[1][1]].decode().strip()]
                if bl: lost.append((b,ascii(t),[(g[0],g[1],len(g[4])) for g in r['glyphs']]))
print(len(fs),tot)
for k,v in sorted(leaves.items()): print(k,len(v),v[:2])
print('served with a blank glyph:',len(lost)); 
seen=set()
for l in lost:
    if (l[0]) not in seen: seen.add(l[0]); print('  ',l)
