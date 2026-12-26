import random,sys
rnd=random.Random(int(sys.argv[1])); n=int(sys.argv[2])
f=lambda v:('%.3f'%v).rstrip('0').rstrip('.')
def span(lo,hi):
    a=rnd.randrange(round(lo*10),round(hi*10)); b=rnd.randrange(a+1,round(hi*10)+1); return a/10,b/10
def box(x,y,z): return "B %s %s %s %s; %s %s"%tuple(map(f,(*x,*y,*z)))
for i in range(n):
    qs=[(box(span(-1.2,1.2),span(-1.2,1.2),(1,1.5)) if rnd.random()<.8 else "D %s 0 %s; 1 1.5"%(rnd.choice(["0",".3","-.4"]),rnd.choice([".3",".5"])))]
    k=rnd.random()
    def tool():
        z=rnd.choice([(.5,1),(.5,2),(-.5,1.2),(-.5,1),(1,2)])
        return box(span(-1.3,1.3),span(-1.3,1.3),z) if rnd.random()<.75 else "D %s 0 %s; %s %s"%(rnd.choice(["0",".2"]),rnd.choice([".2",".4"]),*map(f,z))
    if k<.6: op="X"+tool()
    elif k<.72: op="I"+tool()
    elif k<.82: op="U"+tool()
    elif k<.95: op="P %s 0 .5 1 %s 0"%(f(rnd.randrange(-9,10)/10),rnd.choice(["0","1"]))
    else: op="H .1"
    print(f"o{i} | B -1 1 -1 1; 0 1 | {qs[0]} | {op}")
