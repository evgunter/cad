import sys,os,subprocess,re,collections
sys.path.insert(0,'.')
from st import *
b=sys.argv[1]
def con(f):
    """each edge's curve as (kind, numbers) and ends"""
    out=[]
    for i in f.edges():
        a=args(f.r[i]); c=f.curve3(ref(a[3])); k=f.kind(c)
        if k in('ELLIPSE','CIRCLE'):
            q=args(f.r[c]); ax=args(f.r[ref(q[1])]); out.append((k,np.r_[f.pt(ref(ax[1])),f.pt(ref(ax[2])),[float(x) for x in q[2:]]],np.r_[f.vert(ref(a[1])),f.vert(ref(a[2]))]))
    return out
for p,e in [x.split('@') for x in sys.argv[2:]]:
    env={**os.environ,'CAD_TOLERANCE_EPS':e}
    run=lambda q:subprocess.run([f'bin/{b}','read',q],capture_output=True,text=True,env=env).stdout.rstrip('\n').split('\t')
    q='/tmp/claude-0/s/786136430393/scratchpad/t0.step'; open(q,'w').write(open(p).read()); C=[]
    for t in range(4):
        a=run(q)
        if a[0]!='OK': print(p,t,a[3][:200]); break
        q+='.back'; C.append((con(F(q)),a[3],open(q).read().split('DATA;')[1]))
    for t in range(1,len(C)):
        A,B=C[t-1][0],C[t][0]; w=0;v=0
        for k,x,en in A:
            m=[y for y in B if y[0]==k]; y=min(m,key=lambda y:abs(y[1]-x).max()+abs(y[2]-en).max()); w=max(w,abs(y[1]-x).max()); v=max(v,abs(y[2]-en).max())
        print(os.path.basename(p),'trip',t,'->',t+1,'conics',len(A),len(B),'moved %.1e'%w,'ends %.1e'%v,'vol',C[t-1][1],C[t][1],'bytes same',C[t-1][2]==C[t][2])
