from fuzz import *
seed,i=int(sys.argv[1]),int(sys.argv[2]); rnd.seed(seed*1000003+i)
a,b,mv,ang=scene(); turned=rnd.random()<.5
if len(sys.argv)>3: turned=bool(int(sys.argv[3]))
def build(doc):
    na,fa=a.node(doc); nb,fb=b.node(doc)
    return [(na,fa),(nb,fmul(turnframe((0,0,1),ang,mv),fb))]
s,x,n=check(build,turned)
print(a,b,mv,ang,turned); print(s,n,oracle(a,b,mv,ang))
for l in check.full[:8]+check.co: print('  ',l[:420])
