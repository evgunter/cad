# truth.py <head json> : the side that a seam's crossing says "entering", held to the geometry of the block and its bores
import sys,json,math,collections,sp
H=json.load(open(sys.argv[1])); X0={'cross':0.,'crosseq':0.,'crossoff':.15,'bore':None}; RY={'cross':.4,'crosseq':.5,'crossoff':.4}
cr=lambda a,b:(a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]); dot=lambda a,b:sum(x*y for x,y in zip(a,b))
unit=lambda a:tuple(x/math.sqrt(dot(a,a)) for x in a)
def face(s,p,x0):   # outward normal of the solid, and away-from-the-face's-own-void gradient, for a face by its name
    if '"From"' in s:
        r=json.loads(s); q=json.dumps(r); first='"read": "57"' in q
        if first: return 'z',unit((-p[0],-p[1],0.))
        return 'y',unit((x0-p[0],0.,1.-p[2]))
    if '"Start"' in s: return 'lo',(0.,0.,-1.)
    if '"End"' in s: return 'hi',(0.,0.,1.)
    return 'side',(math.copysign(1,p[0]),0.,0.) if abs(abs(p[0])-2)<1e-6 else (0.,math.copysign(1,p[1]),0.)
C=collections.Counter()
for k,h in H.items():
    nm=k[3:].rsplit('_',1)[0]
    if nm not in X0 or '+' not in h: continue
    f=sp.scenes[k[3:]]; c=dict(zip(f.__code__.co_freevars,(z.cell_contents for z in f.__closure__))); n=unit(c['n'])
    for s,sg in(('+',1),('-',-1)):
        if isinstance(h[s],str): continue
        for port in(0,1):
            for a,b,t,p in (h[s][port] or {'n':[]})['n']:
                if a!='V' or t!='u' or not isinstance(p,list): continue
                d=json.loads(b)['path']
                if len(d)!=1 or 'CrossingVertex' not in d[0]: continue
                q=d[0]['CrossingVertex']; e=q['edge']['path'][0]
                if not isinstance(q['sense'],dict) or 'Seam' not in e or len(q['edge']['path'])!=1: continue
                A,B=e['Seam']['a'],e['Seam']['b']; en=q['sense']['Through']['entering'][0]; oth=B if en==A else A
                ka,nA=face(json.dumps(en),p,X0[nm]); kb,nB=face(json.dumps(oth),p,X0[nm])
                # along face A, away from what B cut off: each face's material side of the other is where B's outward normal points away
                g=tuple(-(y-nA[i]*dot(nA,nB)) for i,y in enumerate(nB)); T=cr(g,nA)     # A on the left of T
                N=tuple(sg*(1 if port==0 else -1)*x for x in n); v=dot(T,N)
                if abs(v)<1e-3: C['too flat']+=1; continue
                C['spline: bore with bore' if {ka,kb}=={'z','y'} else 'circle or line: bore with cap or side','goes in' if v>0 else 'goes out']+=1
for a,b in C.items(): print(b,a)
