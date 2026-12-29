import sys,collections
n=sys.argv[1]; bs=sys.argv[2:]
def rd(b):
    d={}
    for l in open(f'{n}.{b}.txt'):
        if l[:1].isdigit() and l.endswith('\n'):
            i,r=l.split(' ',1); d[int(i)]=r.split(' | ')[0].strip()
    return d
D={b:rd(b) for b in bs}; ok=lambda x:x=='ok'
print(n,' '.join(f"{b}: {sum(map(ok,d.values()))}/{len(d)}"+(f" WRONG {[(i,v[:80]) for i,v in d.items() if v[:5]=='WRONG'][:3]}" if any(v[:5]=='WRONG' for v in d.values()) else '')+(" PANIC" if any('PANIC' in v for v in d.values()) else '') for b,d in D.items()))
h=D[bs[0]]
for b in bs[1:]:
    lost=[i for i in D[b] if ok(D[b][i]) and i in h and not ok(h[i])]; won=[i for i in h if ok(h[i]) and i in D[b] and not ok(D[b][i])]
    print(f"   against {b}: lost {len(lost)} won {len(won)}",[(i,h[i][:110]) for i in lost[:4]])
    if won: print('       won from',collections.Counter(D[b][i][:80] for i in won).most_common(2))
print('   refusals',collections.Counter(v[:130] for v in h.values() if not ok(v) and v[:5]!='WRONG').most_common(4))
