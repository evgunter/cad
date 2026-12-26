# in band: another member's vertex within, at and past the tolerance of a pinched point, and a pinch whose own two tips are that far apart
from pj import *
scenes.clear()
for i,dl in enumerate((0,3e-10,1e-9,3e-9,1e-8,1e-6)):
    for ax,s in (('x',(1,0,0)),('z',(0,0,1)),('d',(.6,.48,.64))):
        if dl==0 and ax!='x': continue
        o=tuple(dl*c for c in s); mv=lambda d,x,o=o:placed(d,x,slid(*o)); far=lambda d:bx(d,(5,5,0),(.3,.3,.3))
        n2=lambda d:U(d,pyr(d,*DIR[0]),pyr(d,*DIR[1]))
        perm(f'b{i}{ax}third',lambda d,mv=mv,n2=n2,far=far:[n2(d),mv(d,pyr(d,*DIR[2])),far(d)])
        perm(f'b{i}{ax}pinch',lambda d,mv=mv,n2=n2:[n2(d),mv(d,U(d,pyr(d,*DIR[2]),pyr(d,*DIR[3])))])
        perm(f'b{i}{ax}own',lambda d,mv=mv,far=far:[U(d,pyr(d,*DIR[0]),mv(d,pyr(d,*DIR[1]))),far(d),bx(d,(.1,.05,1),(.15,.12,.2))])
        perm(f'b{i}{ax}corner',lambda d,o=o:[pin(d),box(d,(P[0]+o[0],P[0]+.3+o[0]),(P[1]+o[1],P[1]+.3+o[1]),(o[2]-.3,.2)),OTH['side'](d)])
