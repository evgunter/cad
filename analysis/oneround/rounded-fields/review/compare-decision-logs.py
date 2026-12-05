import sys,os,collections
def load(d):
    out={}
    for f in os.listdir(d):
        lines=open(os.path.join(d,f)).read().split("\n")
        test=lines[0][2:]
        m=out.setdefault(test,collections.Counter())
        for l in lines[1:]:
            if not l: continue
            p,o,n,h=l.split("\t")
            m[(p,o)]=(m.get((p,o),(0,0))[0]+int(n), (m.get((p,o),(0,0))[1]+int(h,16))%(1<<64))
    return out
a=load(sys.argv[1]); b=load(sys.argv[2])
tests=sorted(set(a)|set(b))
sign=collections.defaultdict(list); bits=collections.defaultdict(list)
for t in tests:
    x=a.get(t,{}); y=b.get(t,{})
    for k in sorted(set(x)|set(y)):
        if x.get(k,(0,0))[0]!=y.get(k,(0,0))[0]: sign[t].append((k,x.get(k,(0,0))[0],y.get(k,(0,0))[0]))
        elif x.get(k)!=y.get(k): bits[k[0]].append(t)
print("tests",len(a),len(b),"only-a",len(set(a)-set(b)),"only-b",len(set(b)-set(a)))
print("COUNT MOVES:")
for t,v in sign.items():
    print(" ",t)
    for k,m,n in v: print("     ",k,m,"->",n)
print("MARGIN-BITS-ONLY by predicate:")
for p,ts in sorted(bits.items()):
    print(" ",p,len(set(ts)),"tests"); 
    if "-v" in sys.argv:
        for t in sorted(set(ts)): print("      ",t)
