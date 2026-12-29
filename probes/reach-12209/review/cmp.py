import glob,re,os,sys
S=os.path.dirname(os.path.abspath(__file__))+"/out/"
from collections import Counter
def load(tag):
    d={}
    for f in glob.glob(S+tag+".*.txt"):
        suf=f.split(tag+".")[1]
        mode="-".join(x for x in suf[:-4].split("-")[4:])
        for l in open(f):
            m=re.match(r"(\w+ \d+:\d+) (.*)",l)
            if m: d[(m[1],mode)]=m[2]
    return d
A,B=load(sys.argv[1]),load(sys.argv[2])
cl=lambda s: "BAD" if " BAD" in s[:8] else s.split()[0] if s[:2] in("OK","NO","PA") else "ERR "+s.split()[-1]
c=Counter(); ts=[0,0];rat=[]
for k in sorted(A.keys()&B.keys()):
    a,b=A[k],B[k]; fam=k[0].split()[0]+"/"+k[1]
    c[(fam,cl(a),cl(b))]+=1
    ta,tb=[float(re.search(r"s=([\d.]+)",x)[1]) if " s=" in x else 0 for x in(a,b)]
    ts[0]+=ta;ts[1]+=tb; rat.append((tb/(ta+.05),ta,tb,k,cl(a),cl(b)))
    if cl(a)!=cl(b) or "BAD" in (cl(a),cl(b)) or "PANIC" in a+b: print(k,"|",a[:150],"|",b[:170])
print(len(A.keys()&B.keys()),ts)
for k,v in sorted(c.items()): print(v,k)
print(*sorted(rat,reverse=True)[:8],sep="\n")
