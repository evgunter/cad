"""the two scenes of a-rounded-rim-builds-over-a-hole-beside-a-turn, and near variants"""
from run import *
A=[(0.902123,0.133136,0.12939),(0.071635,1.096969,0),(-0.3812,0.793429,-0.42301),(-0.790093,0.339192,0.640241),(-0.529609,-0.811652,0)]
B_=[(0.050983,1.524097,0),(-1.443336,-0.233646,-0.101002),(-0.77865,-1.284503,-0.157721),(0.642273,-1.324278,1.17785)]
for nm,V,r,c,top in(('A',A,.137803,(-.749707,.314839),.958659),('B',B_,.56,(-.235286,-.885586),.972)):
    for w in(.002,.01):
        s=dict(k=nm,V=V,r=r,verb='fillet',foot=[(c[0]+x*w/2,c[1]+y*w/2) for x,y in((-1,-1),(1,-1),(1,1),(-1,1))],kind='blind',t1=1-top,t2=None,pocket=False)
        S,ch=chain(V,r); T=-taken(V,S,ch,r,'fillet'); print(nm,w,'oracle',judge(s),'volume',round(T,8),'without',blend(s,False),'with',[str(x)[:200] for x in blend(s,True)],flush=True)
