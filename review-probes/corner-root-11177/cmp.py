import glob,re,collections,sys
S='/tmp/claude-0/s/377668757204/scratchpad/out/'
def load(t):
    d={}
    for f in glob.glob(S+f'fz-{t}-*.txt')+(glob.glob(S+'m[s0-9]*.txt') if t=='main' else []):
        for l in open(f,errors='replace'):
            m=re.match(r'F (\d+) .*? (\w+)\.(\d+) d=(\S+) rise=(\S+) .*? \| (.*?) \[(\d+)ms\]',l)
            if m: d[int(m[1]),int(m[3])]=(m[2],m[4],m[5],m[6])
    return d
a,b=load(sys.argv[1]),load(sys.argv[2])
c=collections.Counter(); 
for k in sorted(a.keys()&b.keys()):
    x,y=a[k],b[k]; kx,ky=[' '.join(v[3].split()[:3 if 'REF' in v[3] else 2]) for v in (x,y)]
    c[x[0],kx,ky]+=1
    if ('OK' in ky and 'OK' not in kx): print('LOSS',k,x[:3],x[3][:140],'||',y[3][:60])
print(len(a),len(b),len(a.keys()&b.keys()))
for k,v in sorted(c.items(),key=lambda t:-t[1]): print(v,k)
