"the NEITHER cases: the reader at Interval by in_sketch, at f64, at the first reviewed head"
from g6 import *
ex=pickle.load(open(S+'/g6.p','rb')); L=[]
W=open(S+'/g7.cases','w')
for d,g,r,y,x in ex:
    A,B=x[10][3:5]; W.write(f"{x[0]!r} {text(A)} | {text(B)} | {text(B)}\n"); L.append(f"{x[0]!r} 10.0 b plane {x[2]} {text(A)} {text(B)} {text(B)}")

for e in (1e-6,1e-9,1.37e-12):
    for z in pickle.load(open(f'{S}/g8.{e}.p','rb')): W.write(f"{e!r} {text(z[5])} | {text(z[6][0])} | {text(z[6][1])}\n"); L.append(f"{e!r} 10.0 b plane 10 {text(z[5])} {text(z[6][0])} {text(z[6][1])}")
W.close()
def raw(which,L): return subprocess.run([f'{S}/tp-{which}/release/reader-{which}'],input='\n'.join(L),capture_output=True,text=True).stdout.split('\n')
b=raw('h2',L); b0=raw('head',L); cs=[(x[0],10.,x[2],x[10][3],x[10][4]) for *_,x in ex]
f=ask(cs,'h2','f'); i=ask(cs,'h2','i'); i0=ask(cs,'head','i')
h=lambda s,sh:'EXC' if excused(s,sh) else s[:44]
T=collections.Counter()
for (d,g,r,y,x),p,p0,q,w,w0 in zip(ex,b,b0,f,i,i0):
    T['sketch box now '+p[:40],'sketch box 929b '+p0[:40],'f64 '+h(q,x[2])[:12],'929b i '+h(w0,x[2])[:12]]+=1
for k,v in T.items(): print(v,k)

for tag,o in (('now',b),('929b',b0)): print('boxes of g8',tag,collections.Counter(z[:60] for z in o[len(ex):len(L)]))
