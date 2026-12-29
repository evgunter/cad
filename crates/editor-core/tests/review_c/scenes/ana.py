import sys,re,collections
for p in sys.argv[1:]:
    L=open(p).read().split('\n'); T=collections.Counter(); sil=[];bad=[]
    def prs(s):
        m=re.search(r'solids: (\d+), volume: "([^"]*)", records: \[(.*?)\], overlaps: (\d+), added: (\d+), unread: (\d+)',s)
        return m and (m[1],m[2],set(re.findall(r'"([^"]+)"',m[3])),int(m[4]),int(m[5]),int(m[6]))
    i=0
    while i<len(L):
        m=re.match(r'^(\S+) (.*) \[([cr])\]',L[i])
        if not m or L[i].startswith(' '):
            if L[i].startswith('PANIC'): T['PANIC']+=1; bad.append(L[i][:200])
            i+=1; continue
        v,n,b=m[1],m[2],m[3]; T[(v,b)]+=1; g=w=None
        j=i+1; d=[]
        while j<len(L) and L[j].startswith('    '): d.append(L[j].strip()); j+=1
        for x in d:
            if x.startswith('got'): g=x
            if x.startswith('want'): w=x
        note=''
        if g and w:
            G,Wt=prs(g),prs(w)
            if G and Wt:
                miss=Wt[2]-G[2]; extra=G[2]-Wt[2]; o=(G[3:],Wt[3:])
                note=f"miss{sorted(miss)} extra{sorted(extra)} {o}"
                if miss and sum(G[3:])==0: sil.append((n,b,note))
                if sum(Wt[3:])>0 and sum(G[3:])==0 and not extra and v!='SAME': sil.append((n,b,'QUIET '+note))
        if v in('REFUSES','FALSE-OVERLAP','MISSED-OVERLAP','DIFF-BODY','BOTH-REFUSE','ORACLE-REFUSES','I-DIFF') or (v in('DIFF-RECORDS','added','unread') and b=='c'):
            bad.append(f"{v} {n} [{b}] "+(note or ' || '.join(x[:260] for x in d)))
        i=j
    print('==',p.split('/')[-1],dict((' '.join(k) if isinstance(k,tuple) else k,c) for k,c in sorted(T.items(),key=str)),'DONE' if 'done' in L else 'RUNNING')
    for x in bad: print('  ',x[:560])
    for x in sil: print('  SILENT?',x)
