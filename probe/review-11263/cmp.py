import sys,collections,glob,os
o='/tmp/claude-0/s/412461550215/scratchpad/o/'
tot=collections.Counter(); shown=collections.Counter(); ex=collections.defaultdict(list)
fams=collections.defaultdict(collections.Counter)
for h in sorted(glob.glob(o+'*.h')):
    m=h[:-1]+'m'
    if not os.path.exists(m): continue
    def rd(f):
        d={}
        for l in open(f):
            p=l.rstrip('\n').split(' ',2)
            if len(p)==3 and p[0] not in('ORDER','VOLBAD') and '/' in p[0]: d[(p[0],p[1])]=p[2]
        return d
    A,B=rd(m),rd(h); fam=os.path.basename(h).split('.')[0]
    # a document's later steps follow its earlier ones: once a step differs in kind, the rest are only-in lines
    for k in B:
        a,b=A.get(k),B[k]
        if a is None: fams[fam]['only head']+=1; continue
        s=lambda x:x.split()[0]
        def core(x): return ' '.join(y for y in x.split() if y[:1]!='U') if x[:4]=='BODY' else x
        kind='same' if a==b else 'names only' if core(a)==core(b) else s(a)+'->'+s(b)
        fams[fam][kind]+=1
        if kind not in('same',):
            key=(fam,kind,a[:100] if a[:3]=='ERR' else '',b[:100] if b[:3]=='ERR' else '')
            shown[key]+=1; ex[key].append(k)
    fams[fam]['only main']+=len(A.keys()-B.keys())
for f,c in fams.items(): print(f,sum(c.values()),dict(c))
for k,n in shown.most_common(40): print(n,*k,ex[k][:4])
