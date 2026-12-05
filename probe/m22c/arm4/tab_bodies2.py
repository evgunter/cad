import sys,re,collections,glob
import os; R=os.environ.get('RD','/home/user/probe2-scratch/runs/'); ARMS=os.environ.get('ARMS','a1 a2 a3').split()
W=[0.05,0.1,0.15,0.2,0.25,0.3,0.35,0.4,0.45]
def pred(s):
    m=re.search(r'predicate: Some\("([^"]+)',s)
    if m: return m.group(1)
    for k in ['Graze','Limit','Pair']:
        if k in s: return k
    return s[:40]
reads=collections.defaultdict(dict); stops={}; wrong=collections.Counter(); took=collections.defaultdict(list); lines=collections.defaultdict(dict)
for a in ARMS:
    for f in ['bricks','slab']:
        for l in open(f'{R}{f}-{a}.out'):
            m=re.match(r'P2 (\S+) w=([0-9.]+) (aim (\S+)|reader) side=(\S+) \| (.*)',l)
            if m:
                body,w,_,lab,side,txt=m.groups(); lab=lab or 'reader'; w=float(w)
                reads[(body,a,lab)][w]=(side,pred(txt)); continue
            m=re.match(r'P2 (\S+) w=([0-9.]+) wrong (\d+)',l)
            if m: wrong[(m.group(1),a)]+=int(m.group(3))
            m=re.match(r'P2 (\S+) w=([0-9.]+) took ([0-9.]+)',l)
            if m: took[(m.group(1),a)].append(float(m.group(3)))
            m=re.match(r'P2 (\S+) w=([0-9.]+) line (\S+) crosses (.*)',l)
            if m: lines[(m.group(1),m.group(3))][float(m.group(2))]=m.group(4)
bodies=['slab','lined','brick','tilt(0.3,0.2)','tilt(-0.45,0.6)']
for b in bodies:
    print('###',b,' wrong:',[wrong[(b,a)] for a in ARMS],' box-seconds (9 boxes, 100 members each):',[round(sum(took[(b,a)]),1) for a in ARMS])
    labs=sorted({k[2] for k in reads if k[0]==b})
    for lab in labs:
        row=[]
        for a in ARMS:
            r=reads.get((b,a,lab),{})
            ok=[w for w in W if r.get(w,('-',))[0] in ('Out','In')]
            # widest contiguous from 0.05
            c=0
            for w in W:
                if r.get(w,('-',))[0] in ('Out','In'): c=w
                else: break
            nxt=next((w for w in W if r.get(w,('-',))[0] not in ('Out','In')),None)
            why=r[nxt][1] if nxt else ''
            sides=set(r[w][0] for w in ok)
            row.append(f"{c or '–'}{'' if not ok or max(ok)==c else ' (also '+','.join(str(w) for w in ok if w>c)+')'}{' stop '+str(nxt)+':'+why if nxt else ''}{' '+'/'.join(sides) if sides-{'Out'} else ''}")
        print(f'  {lab:12s} | '+' | '.join(row))
print()
for (b,lab),d in sorted(lines.items()):
    print('LINE',b,lab, '; '.join(f'{w}:{d[w]}' for w in sorted(d) if True))
