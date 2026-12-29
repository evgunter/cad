S=[]
def a(n,v,p,k): S.append(f"{n} | {v} | {p} | {k}")
v='cri'
C="0.3 edge 1 1 0 1 1 1"
for n,y in dict(clear='1.5 1.8',upto='1.3 1.6',across='1.2 1.6',strip='1.05 1.2',toedge='1.0 1.15',whole='1 1.9').items():
    a('crease wall '+n,v,f"ell ; slab 1 1.2 {y} .25 .75",C)
    a('crease wall flush top '+n,v,f"ell ; slab 1 1.2 {y} .25 1",C)
a('crease edge alone',v,"ell ; prism 3 1 1 1.3 1.1 1.1 1.3 .25 .75",C)
a('crease edge alone big',v,"ell ; prism 4 1 1 1.6 1.1 1.7 1.7 1.1 1.6 .25 .75",C)
a('crease edge alone point',v,"less slab 0 3 0 3 0 3 slab 1 3 1 3 1 3 ; prism 4 1 1 1.6 1.1 1.7 1.7 1.1 1.6 1.5 2","0.3 edge 1 1 1 1 1 3")
for n,b in dict(clear='.2 .5',upto='.4 .7',across='.5 .9',strip='.75 .95',stripedge='.75 1.2',beyond='.5 1.4',edge='1 1.3').items():
    a('ridge top '+n,v,f"slab 0 1 0 1 0 1 ; slab {b} .2 .8 1 1.4","0.3 edge 1 0 1 1 1 1")
    a('ridge top full '+n,v,f"slab 0 1 0 1 0 1 ; slab {b} 0 1 1 1.4","0.3 edge 1 0 1 1 1 1")
a('ridge corner point',v,"slab 0 1 0 1 0 1 ; slab 1 1.5 1 1.5 1 1.5","0.3 edge 1 0 1 1 1 1")
a('ridge cap touch strip',v,"slab 0 1 0 1 0 1 ; slab .8 .95 1 1.4 .8 .95","0.3 edge 1 0 1 1 1 1")
a('ridge cap touch cross',v,"slab 0 1 0 1 0 1 ; slab .5 1 1 1.4 .5 1","0.3 edge 1 0 1 1 1 1")
a('ridge cap touch clear',v,"slab 0 1 0 1 0 1 ; slab .2 .5 1 1.4 .2 .5","0.3 edge 1 0 1 1 1 1")
R="0.2 rim 0 0 1 .5"
for n,p in dict(clear='slab -.1 .1 -.15 .1 1 1.4',upto='rod 0 0 .3 1 1.4',uptosq='slab -.3 .2 -.1 .1 1 1.4',across='slab -.1 .45 -.1 .1 1 1.4',strip='slab .35 .45 -.05 .05 1 1.4',rimalone='slab .5 .9 -.2 .2 1 1.4',over='slab -.7 .7 -.7 .7 1 1.4',rodstrip='rod .4 0 .05 1 1.4',rodacross='rod .3 0 .1 1 1.4',wallclear='slab .5 .9 -.2 .2 .2 .6',wallacross='slab .5 .9 -.2 .2 .6 1',wallstrip='slab .5 .9 -.2 .2 .85 .95').items():
    a('rim '+n,v if n not in('wallclear','wallacross','wallstrip') else 'cr',f"rod 0 0 .5 0 1 ; {p}",R)
P="both slab -2 2 -2 2 0 1 rod 0 0 .5 .5 2"; F="0.3 rim 0 0 1 .5"
for n,p in dict(clear='slab 1 1.4 -.2 .2 1 1.4',upto='slab .8 1.4 -.2 .2 1 1.4',across='slab .7 1.4 -.2 .2 1 1.4',strip='slab .6 .7 -.05 .05 1 1.1',creasept='slab .5 .7 -.05 .05 1 1.1',wallclear='slab .5 .8 -.2 .2 1.4 1.8',wallupto='slab .5 .8 -.2 .2 1.3 1.8',wallacross='slab .5 .8 -.2 .2 1.2 1.8',round='less slab -1.5 1.5 -1.5 1.5 1 1.4 rod 0 0 .9 .9 1.5',roundupto='less slab -1.5 1.5 -1.5 1.5 1 1.4 rod 0 0 .8 .9 1.5',roundin='less slab -1.5 1.5 -1.5 1.5 1 1.4 rod 0 0 .7 .9 1.5').items():
    a('foot '+n,'cr',f"{P} ; {p}",F)
for n,p in dict(clear='.2 .6 .2 .6',upto='.7 1 1.3 1.6',over='.8 1.6 .8 1.6',overonly='1.02 1.1 1.02 1.1',notch='1 2 1 2',notchin='1 1.2 1 1.2',edge='1.3 1.6 1 1.3',cornerpt='1.3 1.8 1.0 1.8').items():
    x=p.split(); a('cap end top '+n,v,f"ell ; slab {p} 1 1.4",C); a('cap end bottom '+n,'cr',f"ell ; slab {p} -.4 0",C)
B2="0.2 edge 1 0 1 1 1 1 , edge 0 1 1 1 1 1"; B3=B2+" , edge 1 1 0 1 1 1"
for m,k in (('two',B2),('three',B3)):
    for n,p in dict(clear='.2 .6 .2 .6',upto='.4 .8 .4 .8',across='.5 .9 .5 .9',strip='.85 .95 .3 .6',corner='.85 .95 .85 .95',cornerpt='1 1.4 1 1.4',edge='1 1.4 .2 .7').items():
        a(f'corner {m} {n}',v,f"slab 0 1 0 1 0 1 ; slab {p} 1 1.4",k)
RM="less slab 0 3 0 3 0 3 slab 1 3 1 3 1 3"; K2="0.3 edge 1 1 1 3 1 1 , edge 1 1 1 1 3 1"; K3=K2+" , edge 1 1 1 1 1 3"
for m,k in (('two',K2),('three',K3)):
    for n,p in dict(clear='1.6 2 1.6 2',upto='1.3 2 1.3 2',across='1.2 2 1.2 2',strip='1.1 1.2 1.6 2',corner='1.05 1.15 1.05 1.15',cornerat='1 1.1 1 1.1').items():
        a(f'room {m} {n}',v,f"{RM} ; slab {p} 1 1.2",k)
X="0.2 edge 1 1 0 1 1 1 , edge 1 1 1 2 1 1 , edge 1 1 1 1 2 1"
for n,p in dict(clear='1 1.2 1.5 1.8 .2 .5',upto='1 1.2 1.2 1.5 .2 .5',across='1 1.2 1.1 1.5 .2 .5',strip='1 1.1 1.05 1.15 .2 .5',top='.3 .6 .3 .6 1 1.4',topclear='.3 .5 1.3 1.7 1 1.3',wallhigh='1 1.2 1.5 1.8 .5 1',wallcut='1 1.2 1.5 1.8 .85 .95',pocket='1 1.02 1.01 1.02 .95 .97').items():
    a('mixed '+n,v,f"ell ; slab {p}",X)
# alike
U="0.2 edge 1 1 0 1 1 1 , edge 1 1 1 1 1 2"
a('alike stack',v,"slab 0 1 0 1 0 1 ; slab 0 1 0 1 1 2",U)
a('alike stack shrunk',v,"slab 0 1 0 1 0 1 ; slab .5 1 .4 1 1 2",U)
a('alike ells',v,"ell ; prism 6 0 0 2 0 2 1 1 1 1 2 0 2 1 2",U)
a('alike ell and block',v,"ell ; slab 0 1 0 1 1 2",U)
a('alike kiss edge',v,"slab 0 1 0 1 0 1 ; slab 1 2 1 2 0 1","0.2 edge 1 1 0 1 1 1")
a('alike kiss edge tops',v,"slab 0 1 0 1 0 1 ; slab 0 1 1 2 1 2","0.2 edge 0 1 1 1 1 1")
a('alike side ridge',v,"slab 0 1 0 1 0 1 ; slab 1 2 0 1 0 1","0.2 edge 1 0 1 1 1 1")
a('alike side ridge run',v,"slab 0 1 0 1 0 1 ; slab 1 2 0 1 0 1","0.2 edge 0 0 1 1 0 1 , edge 1 0 1 2 0 1")
a('alike rods',v,"rod 0 0 .5 0 1 ; rod 0 0 .5 1 2",R)
a('alike rods outer','cr',"rod 0 0 .5 0 1 ; rod 0 0 .4 1 2","0.1 rim 0 0 1 .5 , rim 0 0 2 .4")
a('alike rods both top','cr',"rod 0 0 .5 0 1 ; rod 1 0 .5 0 1","0.2 rim 0 0 1 .5 , rim 1 0 1 .5")
a('alike posts','cr',"both slab -1 1 -1 1 0 1 rod 0 0 .3 .5 2 ; both slab 1 3 -1 1 0 1 rod 2 0 .3 .5 2","0.3 rim 0 0 1 .3 , rim 2 0 1 .3")
a('alike room corner',v,"slab 0 1 0 1 0 1 ; slab 1 2 0 1 0 1",B3+" , edge 1 1 0 1 1 1 , edge 1 1 1 2 1 1")
a('two fills facing',v,"ell ; prism 6 1.05 1.05 2.5 1.05 2.5 1.6 1.6 1.6 1.6 2.5 1.05 2.5 0 1","0.3 edge 1 1 0 1 1 1 , edge 1.05 1.05 0 1.05 1.05 1")
a('fill onto fill',v,"ell ; prism 6 1 1 2 1 2 3 0 3 0 2 1 2 0 1","0.3 edge 1 1 0 1 1 1 , edge 1 2 0 1 2 1")
open('plain.txt','w').write('\n'.join(S)+'\n'); print(len(S))
