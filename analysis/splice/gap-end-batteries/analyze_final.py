import sys, collections
def load(v):
    out=[]
    for line in open(f'judged.{v}'):
        p=line.rstrip('\n').split('\t')
        tag='E' if p[0]=='E' else 'R'
        q=p[2:] if tag=='E' else p[1:]
        key=(tag,p[1] if tag=='E' else p[0],q[0],q[1])
        verdict=p[-4]; ends=p[-1][5:].split(","); self_d=[float(x) for x in p[-3].split(",")] if p[-4]!="NOTRUTH" else [9,9]; label=p[-2]
        cls=verdict.split()[0]
        out.append((key,tag,int(p[1] if tag=='E' else p[0]),cls,verdict,ends,q[3],q[5],q[6] if len(q)>6 else '',q[7] if len(q)>7 else '',self_d,label))
    return out
M,H12,H=load('main'),load('head12b'),load('head4')
assert [x[0] for x in M]==[x[0] for x in H]
# rows lying on the surface: every arc's ends on,on
rows=collections.defaultdict(list)
for x in M:
    rows[(x[1],x[2])].append(x[5])
lying={k for k,v in rows.items() if k[0]=='R' and all(e==['on','on'] for e in v)}
print('lying rows', len(lying), 'arcs', sum(len(rows[k]) for k in lying))
def tally(sel, label):
    for tag in ['R','E']:
        c=collections.Counter()
        for m,h12,h in zip(M,H12,H):
            if m[1]!=tag or (tag,m[2]) in lying: continue
            c[(m[3],h12[3],h[3])]+=1
        print(label, tag, sum(c.values()))
        for k,n in sorted(c.items(), key=lambda kv:-kv[1]): print('   main %-6s -> 1-2 %-6s -> all %-6s %d'%(k+(n,)))
tally(None,'transitions')
for v,L in [('main',M),('head12',H12),('head',H)]:
    w=[x for x in L if x[3]=='WRONG' and (x[1],x[2]) not in lying]
    print(v,'WRONG',len(w), collections.Counter(x[4].split()[1].split('-')[0]+'-'+'-'.join(x[4].split()[1].split('-')[1:3]) for x in w).most_common(8))
print('--- head WRONG')
for m,h in zip(M,H):
    if h[3]=='WRONG' and (h[1],h[2]) not in lying: print(h[1],h[2],h[6],h[7],h[8][:80],h[4][:120],h[5])
print('--- OK->OK->REF (item 3 alone)')
for m,h12,h in zip(M,H12,H):
    if (m[1],m[2]) in lying: continue
    if m[3]=='OK' and h12[3]=='OK' and h[3]=='REF': print(h[1],h[2],'past',h[6],'ends',h[5],'main',m[8][:60],'|',h[9][:110])
