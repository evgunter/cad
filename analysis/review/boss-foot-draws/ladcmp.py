import glob,collections
rd=lambda p:{tuple(t[:5]):t[5] for t in (l.rstrip('\n').split('|') for l in open(p)) if len(t)==6}
M,N=rd('lad_before.txt'),rd('lad_after.txt'); C=collections.Counter(); b=lambda x:x=='built'; n=0
for f in glob.glob('lad?.txt'):
    for l in open(f):
        t=l.rstrip('\n').split('|')
        if t[0]!='L': continue
        k=tuple(t[1:6]); old,new,vol=t[6],t[7],t[8]; n+=1; C['new builds']+=b(new); C['old builds']+=b(old); C['lost']+=b(old) and not b(new); C['panic']+='PANIC' in new; C['vol '+vol.split()[0]]+=1
        if k in M: C['in both']+=1; C['before.txt']+=b(M[k]); C['after.txt']+=b(N[k]); C['here (same requests)']+=b(new); C['off (same requests)']+=b(old)
        if k in N and b(N[k]) and not b(new): C['built on 12-26, refused here']+=1; print('LESS',k,new[:80])
        if k in N and not b(N[k]) and b(new): C['refused on 12-26, built here']+=1
        if vol[:5] in('WRONG','INVAL'): print(l.strip()[:200])
print(n,'requests',*sorted(C.items()),sep='\n')
