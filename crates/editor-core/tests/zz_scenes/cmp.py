import re,sys,collections
def load(fs):
    d={}
    for f in fs:
        for l in open(f):
            m=re.search(r"R (.+?) (\w+(?:\.\w+)?) (ok .*|REFUSED.*)$",l)
            if m: d[(m[1],m[2])]=m[3]
            m=re.search(r"R (.+?) \? (PANIC.*)$",l)
            if m: d[(m[1],"?")]=m[2]
    return d
d=load(sys.argv[1].split(","))
g=collections.defaultdict(dict)
for (n,i),v in d.items():
    k=re.sub(r"/o\d$","",n)
    if n.startswith("F2"): k=n[:-2]
    elif n.startswith("F "): k=re.sub(r" (cap|b)/.*?(V.|.V)$",lambda m:" "+"".join(sorted(m[2])),n)+" "+i
    g[(k,i)][n]=v
z=0
for k,v in g.items():
    s={re.sub(r".*names=","",x)[:60] if x.startswith("ok") else "NO" for x in v.values()}
    if len(v)>1: z+=1
    if len(s)>1: print("ORDER",k,v)
print(len(d),"results",sum(x.startswith("ok") for x in d.values()),"ok;",z,"groups in several orders;", collections.Counter(x[:75] for x in d.values() if not x.startswith("ok")))
print("invalid/tied/nan", [k for k,x in d.items() if "INVALID" in x or "nan" in x.lower()][:5], sum("ties0" not in x for x in d.values() if x.startswith("ok")))
if len(sys.argv)>2:
    b=load(sys.argv[2].split(","))
    c=collections.Counter()
    for k in b:
        if k in d:
            o=(b[k].startswith("ok"),d[k].startswith("ok")); c[o]+=1
            if o==(True,False): print("LOST",k,b[k][:150],"|",d[k][:200])
            if o==(True,True):
                f=lambda x:re.search(r"S\d+ F\d+ E\d+ V\d+ ties\d+ vol=\S{9}",x)[0]
                if f(b[k])!=f(d[k]): print("DIFF",k,f(b[k]),"->",f(d[k]))
    print(c, len(b))
