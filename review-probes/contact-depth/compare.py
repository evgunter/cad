import glob,os,re,collections,sys
S='/tmp/claude-0/s/796588781816/scratchpad'
def rd(p):
    d={}
    if os.path.exists(p):
        for l in open(p):
            if l.startswith('ROW') and ' | ' in l and l.endswith('\n'):
                k,v=l[4:-1].split(' | ',1); d[k]=v
    return d
def tm(p):
    return sum(float(l.split()[1]) for l in open(p) if l.startswith('TIME')) if os.path.exists(p) else 0
def kind(v): return ' '.join(v.split()[:2]) if v.startswith('Refused') else v.split()[0]
tot=collections.Counter(); T=[0,0]
for a,b in (('mm1','w1'),('mm2','w2'),('mm3','w3'),('ml','wl')):
    for p in sorted(glob.glob(f'{S}/{a}/*.on')):
        f=os.path.basename(p); m,n=rd(p),rd(f'{S}/{b}/{f}')
        if not n and '-p' in sys.argv: continue
        T[0]+=tm(p+'.t'); T[1]+=tm(f'{S}/{b}/{f}.t')
        for k in m.keys()|n.keys():
            x,y=m.get(k),n.get(k)
            t=(kind(x) if x else 'MISSING',kind(y) if y else 'MISSING'); tot[a,t]+=1
            if t[0]!=t[1]: print(a,f,k,'\n   main:',(x or '-')[:330],'\n   new: ',(y or '-')[:330])
for k,v in sorted(tot.items()): print(v,k)
print('secs main %.0f new %.0f'%tuple(T))
