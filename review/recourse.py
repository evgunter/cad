"writes the refused off-corner loops again with the corner put on both stated curves"
import sys,collections; sys.path.insert(0,__import__('os').path.dirname(__import__('os').path.abspath(__file__)))
from judge import *
eps=float(sys.argv[2])
class Stated(Held):
    def __init__(s,k,n,end):
        Held.__init__(s,k,n,end)
        if k=='E': s.c=(A(n[2]),A(n[3]))
def ang(h,x,y):
    v=h.of(x,y); return math.atan2(float(v[1]),float(v[0]))
def fix(line):
    t,f,i,r,fnd,un,l=judge(line)
    if f=='VALID' or not f.startswith(('Crossing','Undecided','MeetingUnread')): return None
    segs=[seg_of(x) for x in line.rstrip().split('|')[4].split(';') if x]; n=len(segs)
    m=re.search(r'\((\d+),(\d+)\)',f)
    # the drawn pair: the two curved, or the first two
    H=[Held(k,v,segs[(j+1)%n][1][:2]) for j,(k,v) in enumerate(segs)]
    pair=None
    for a in range(n):
        b=(a+1)%n; q=H[b].a
        o=max(abs(H[a].off(*q)),abs(H[b].off(*q)))/eps
        if H[a].k==H[b].k=='L': continue
        # the ellipse as stated may miss the corner though the held one does not
        sa,sb=Stated(*segs[a],segs[b][1][:2]),Stated(*segs[b],segs[(b+1)%n][1][:2])
        o=max(o,abs(sa.off(*q))/eps,abs(sb.off(*q))/eps)
        if o>1e-2 and (pair is None or o>pair[0]): pair=(o,a,b,sa,sb,q)
    if not pair: return None
    o,a,b,sa,sb,q=pair
    if m and set(map(int,m.groups()))!={a,b}: return None
    pts=crossings(sa,sb)
    c='wrong' if [x for x in fnd if x[0]>10*eps and x[2]>10*eps] else 'sound' if not [x for x in fnd if x[0]>10*eps] else 'thin'
    kind=re.split(r'[({:]',f)[0]
    if not pts: return kind,c,None
    p=min(pts,key=lambda p:float(((p[0]-q[0])**2+(p[1]-q[1])**2).sqrt()))
    d=float(((p[0]-q[0])**2+(p[1]-q[1])**2).sqrt())/eps
    new=[(k,list(v)) for k,v in segs]
    new[b][1][:2]=[float(p[0]),float(p[1])]
    def sweep(h,p,q,w):
        d=ang(h,*q)-ang(h,*p); return d+2*math.pi*round((w-d)/(2*math.pi))
    e=segs[(b+1)%n][1][:2]; e=(A(e[0]),A(e[1]))
    if sa.k!='L': new[a][1][-1]=sweep(sa,H[a].a,p,new[a][1][-1])
    if sb.k!='L': new[b][1][-1]=sweep(sb,p,e,new[b][1][-1])
    return kind,c,d,';'.join(k+' '+' '.join(repr(x) for x in v) for k,v in new)+';'
if __name__=='__main__':
    T=collections.Counter()
    with Pool(4) as p, open(sys.argv[3],'w') as g:
        for j,x in enumerate(p.imap(fix,open(sys.argv[1]),64)):
            if x is None: continue
            if x[2] is None: T[x[:2]+('the curves never meet',)]+=1; continue
            far='moved <1e' if x[2]<1 else 'moved <10e' if x[2]<10 else 'moved <1000e' if x[2]<1000 else 'moved farther'
            g.write(f'{x[0]},{x[1]},{far}|{x[3]}\n')
    for k,v in sorted(T.items()): print(v,*k,sep='\t')
