from geo import *
def parse(t):
    w=t.split(); out=[]; i=0
    while i<len(w):
        n={'L':4,'A':8,'E':11}[w[i]]; out.append((w[i],*map(float,w[i+1:i+1+n]))); i+=n+1
    return out
def show(eps,sh,t,lanes='fi'):
    a,b=parse(t); W=(a[1:3],a[3:5])[int(sh[0])]; V=(mpf(W[0]),mpf(W[1]))
    print('off carriers/ε',float(off(a,V)/eps),float(off(b,V)/eps))
    for x in crossings(a,b):
        ta,tb=par(a,x),par(b,x); print(' X at',float(hypot(x[0]-V[0],x[1]-V[1])),'m on',rng(a)[0]<=ta<=rng(a)[1],rng(b)[0]<=tb<=rng(b)[1])
    (b0,b1)=rng(b); tv=par(b,V); end=b1 if abs(tv-b0)<abs(tv-b1) else b0
    print(' heights/ε along b:',' '.join('%.3g'%float(off(a,pt(b,tv+(end-tv)*mpf(10)**(mpf(k)/2)))/eps) for k in range(-12,1)))
    for l in lanes: print(' ',l,ask([(eps,10.0,sh,a,b)],lane=l)[0], '| base', ask([(eps,10.0,sh,a,b)],'base',l)[0])
if __name__=='__main__': show(float(sys.argv[1]),sys.argv[2],sys.argv[3])
