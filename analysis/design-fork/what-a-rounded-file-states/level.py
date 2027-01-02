exec(open('planes.py').read().split("for name,make in")[0])
def run(V,F,d,names):
    pl=printed(V,F,d); import types
    global solve
    src=open('planes.py').read(); s=src[src.index("def solve"):src.index("def greedy")].replace("return res,max(map(mv,range(nF)))","return res,[mv(k) for k in range(nF)]")
    ns=dict(globals()); exec(s,ns); r=ns['solve'](V,F,pl); print(names,'residual %.1e'%r[0],'moves',' '.join('%.1e'%m for m in r[1]))
# wedges standing level, off the origin: faces 0 floor, 4 middle, 6 top are level
off=np.array([.123456789123,.987654321987,0.])
I=np.eye(3); rot=lambda:I
V,F=wedges(.67,1.19); V=[v+off for v in V]; F=[f[1:]+f[:1] for f in F]; run(V,F,8,'level wedges (level: 0,4,6)')
# octahedron-like: a level face at a corner with three leaning ones
Xs=[np.array([np.cos(a),np.sin(a),0]) for a in (0.1,2.2,4.3)]+[np.array([.9*np.cos(a),.9*np.sin(a),1.1]) for a in (1.2,3.3,5.3)]
T=[[0,1,2],[3,4,5],[0,1,3],[1,2,4],[2,0,5],[3,4,1],[4,5,2],[5,3,0]]
run([x+off for x in Xs],T,8,'antiprism (level: 0,1)')
