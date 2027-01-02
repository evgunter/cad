import re,glob,collections
S='/tmp/claude-0/s/796556516440/scratchpad/out/'
def load(p):
    d={}
    for l in open(p):
        m=re.match(r'(\d+) (\S+) (.*) @(\d+)$',l.rstrip())
        if m: d[(m[1],m[2])]=(m[3],int(m[4]))
    return d
T=collections.Counter(); ops=collections.Counter(); ms=[0,0]; pairs=collections.Counter(); idn=bad=0; worst=0; rk=collections.Counter()
for h in sorted(glob.glob(S+'Lhead-*')):
    b=h.replace('Lhead','Lbase')
    import os
    if not os.path.exists(b): b=b+'.tmp' if os.path.exists(b+'.tmp') else b[:-4]
    if not os.path.exists(b): continue
    H,B=load(h),load(b)
    sp=lambda s:(lambda m:(m[1],float(m[2])) if m else None)(re.match(r'ok (\S+) v(\S+)',s))
    for k in H:
        if k not in B: continue
        x,y=B[k][0],H[k][0]
        if k[1] in 'AB': continue
        T['n']+=1; ms[0]+=B[k][1]; ms[1]+=H[k][1]; p,q=sp(x),sp(y); op=re.sub(r'^.*:','',k[1]); op='bool' if k[1] in('U','I','S','r') else op
        ops[(op,'okB' if p else 'refB')]+=1
        if not q: rk[y[:70]]+=1
        if x==y or (p and q and p[0]==q[0] and abs(p[1]-q[1])<=1e-7*abs(p[1])): T['same']+=1; continue
        tag='GAIN' if q and not p else 'LOST' if p and not q else 'DIFF'; T[tag]+=1
        print(tag,os.path.basename(h)[6:-4],*k,'\n  B',x[:200],'\n  H',y[:200])
    for i in {k[0] for k in H}:
        g=lambda o: sp(re.sub(r'^ok (\S+) v',r'ok \1 v',H[(i,o)][0])) if (i,o) in H else None
        A,Bb,U,I,S_=map(g,('A','B','U','I','S'))
        if A and Bb: pairs[H[(i,'A')][0].split()[1]+'/'+H[(i,'B')][0].split()[1]]+=1
        for w,e in ((S_ and I and A and (S_[1]+I[1],A[1]),'S+I'),(U and S_ and Bb and (U[1]-S_[1],Bb[1]),'U-S')):
            if w:
                idn+=1; r=abs(w[0]-w[1])/w[1]; worst=max(worst,r)
                if r>1e-5: bad+=1; print('VOL',os.path.basename(h),i,e,w)
print(dict(T),'ms',ms); print(dict(ops)); print('identities',idn,'bad',bad,'worst',worst); print(dict(pairs)); print(rk.most_common(8))
