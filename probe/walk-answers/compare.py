import sys,re,glob,collections
def load(t):
    d={};tm=[0]*7;o={}
    for f in sorted(glob.glob(t+".*.txt")):
        for l in open(f):
            if l.startswith("TIME"):
                tm=[a+float(b) for a,b in zip(tm,re.findall(r"[-\d.e]+",l[5:]))];continue
            p=l.split(None,3)
            if p[2]=="ORDERS": o[(int(p[0]),int(p[1]))]=p[3].strip();continue
            d[(int(p[0]),int(p[1]),p[2])]=p[3].strip()
    return d,tm,o
h,th,oh=load("head");b,tb,ob=load("base")
c=collections.Counter();ex=collections.defaultdict(list)
def pts(l): return [ (float(a),float(b2),k) for a,b2,k in re.findall(r'\(([-\d.e]+), ([-\d.e]+), "(\w+)"\)',l)]
for k in sorted(h):
    x,y=h[k],b[k]; X,Y=x.startswith("OK"),y.startswith("OK")
    t={(1,1):"both",(1,0):"head only",(0,1):"MAIN ONLY",(0,0):"neither"}[(X,Y)]
    c[(k[0],t)]+=1
    if t=="MAIN ONLY": ex[t].append((k,x,y))
    if X and Y:
        p,q=pts(x),pts(y)
        if len(p)!=len(q) or [m[2] for m in p]!=[m[2] for m in q] or any(abs(m[0]-n[0])+abs(m[1]-n[1])>1e-12 for m,n in zip(p,q)):
            c[(k[0],"DIFFER")]+=1; ex["DIFFER"].append((k,x,y))
    for t2,l in(("head",x),("base",y)):
        if "wrong=Some" in l: c[(k[0],"WRONG "+t2)]+=1; ex["WRONG "+t2].append((k,l))
        m=re.search(r"far=(\S+)",l)
        if m and float(m[1])>1e-8: c[(k[0],"far>e "+t2)]+=1; ex["far "+t2].append((float(m[1]),k,l))
print("readings",len(h),"base",len(b)); 
for f in range(7): print(f,{k[1]:v for k,v in sorted(c.items()) if k[0]==f},"time head %.1f base %.1f"%(th[f],tb[f]))
print("orders: head",len(oh),"base",len(ob))
for t,v in ex.items():
    print("==",t,len(v))
    for e in (sorted(v,reverse=True) if t.startswith("far") else v)[:4]: print("   ",str(e)[:700])
