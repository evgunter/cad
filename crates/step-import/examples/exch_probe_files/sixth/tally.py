import re,sys,glob,collections
from cls import residue
def read(f):
    d={};want={}
    for l in open(f):
        m=re.match(r"ORDER (\S+) (\[[^\]]*\]) (\S+) ?(.*)",l)
        if m: d[m[1],m[2]]=(m[3],m[4])
        m=re.match(r"CASE (\S+) (.*)",l)
        if m: want[m[1]]=m[2]
    return d,want
for p in sorted(glob.glob("pb/pr_*")):
    a,wa=read(p); q=p.replace("/pr_","/main_")
    try: b,_=read(q)
    except FileNotFoundError: b={}
    c=collections.Counter(v[0] for v in a.values()); both=set(a)&set(b)
    t=collections.Counter((b[k][0],a[k][0]) for k in both)
    diff=[k for k in both if a[k]!=b[k]]
    inv=collections.defaultdict(set)
    for (case,o),v in a.items():
        if v[0] in("right","WRONG"): inv[case].add(v[1])
    print(p[3:],"cases",len(wa),dict(c),"| main->pr",{f"{x[0]}>{y}" if 0 else f"{x[0]}>{x[1]}":n for x,n in t.items() for y in [0]},"| said differs",len(diff),"| cases of several tables",[k for k,v in inv.items() if len(v)>1])

    for v in ("WRONG",):
        w=collections.defaultdict(list)
        for (case,o),x in a.items():
            if x[0]==v: w[case].append(o)
        for case,os in w.items():
            try: r=residue(wa[case])
            except Exception as e: r="?"
            print("   ",v,case,len(os),"of",sum(k[0]==case for k in a),"| residue shape",r,"| main:",dict(collections.Counter(b.get((case,o),("-",))[0] for o in os)))
    for k in both:
        if a[k][0] in("REFUSED","PANIC") and b[k][0] not in("REFUSED","PANIC") or (b[k][0]=="right" and a[k][0]!="right"): print("   REGRESSION",k,b[k][0],a[k])
