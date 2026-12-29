src=open('cv2.py').read().split("if sys.argv[1]=='2'")[0]; import sys; sys.argv=['x','2']; exec(src)
S=Q(lambda:[rect(0,0,4,1)]);H=Q(lambda:[loop([(1,0),(3,0,1)])]);R=Q(lambda:[r1(0,0,4,3,.5)]);D=Q(lambda:[circ(3.5,1,1)])
for n,t in {'disc,half,strip':[(D,(.5,0,0)),(H,(0,.25,1)),(S,(.5,0,2))],'strip,r1,r1':[(S,(0,.25,0)),(R,(0,0,1)),(R,(0,0,2))]}.items():
    print(n,cut(t,rect(-2,-2,6,5),.5,1 if n[0]=='s' else 2,'asm',range(3)),flush=True)
