import sys; sys.argv=['x','2x']
src=open('cv2.py').read().split("if sys.argv[1]=='2'")[0]; exec(src)
sh={'half':Q(lambda:[loop([(1,0),(3,0,1)])]),'strip':Q(lambda:[rect(0,0,4,1)]),'post2':Q(lambda:[circ(3.5,1,1)]),'block':Q(lambda:[rect(1,.2,3,3)]),'sq':Q(lambda:[rect(0,0,4,3)])}
full=[('post2',(.5,0,0)),('half',(0,.25,1)),('strip',(.5,0,2))]
T={'full':full,'lower two':full[:2],'upper two':full[1:],'half on strip':[('strip',(0,0,0)),('half',(0,.25,1))],'disc crossing edge + strip':[('post2',(0,0,0)),('strip',(0,0,1))],
 'disc,sq,strip':[('post2',(0,0,0)),('sq',(0,.25,1)),('strip',(.5,0,2))],'strip,half,strip':[('strip',(0,0,0)),('half',(0,.25,1)),('strip',(.5,0,2))],'half simple':[('strip',(0,0,0)),('half',(0,.25,1)),('strip',(0,0,2))]}
for n,t in T.items():
    k=len(t)
    for w,(z,h) in {'inside':(-.5,k+1),'through':(.5,k-1)}.items():
        print(n,w,[cut([(sh[s],o) for s,o in t],rect(-2,-2,6,5),z,h,md,range(k)) for md in ('asm','u')],flush=True)
