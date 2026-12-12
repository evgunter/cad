import collections, sys
tag = sys.argv[1]
meta = {}
try:
    for l in open(tag + ".meta"):
        p = l.rstrip("\n").split("\t"); meta[p[0]] = p[1]
except FileNotFoundError: pass
rows=[l.rstrip("\n").split("\t") for l in open(tag + ".oracle.tsv")]
def bucket(e): return "e<1e-9" if e<1e-9 else "e<1e-6" if e<1e-6 else "e<1e-3" if e<1e-3 else "e<1e-2" if e<1e-2 else "e<1e-1" if e<0.1 else "clear"
for who,col in (("head",11),("base",12)):
    tot=collections.Counter(); bad=collections.Counter(); ex={}
    for r in rows:
        t = meta.get(r[0], r[1])
        if r[2]=="?": tot[(t,"unjudged")]+=1; continue
        b = bucket(float(r[3]))
        tot[(t,b)]+=1
        if r[col]!=r[2]:
            dec = not r[col].startswith("Esc")
            k=(t,b,"want "+r[2],"got "+r[col], "DECIDED-WRONG" if dec and not r[2].startswith("Esc") else "decided-in-band" if dec else "refused")
            bad[k]+=1; ex.setdefault(k, r)
    print("==",who); 
    for k,v in sorted(tot.items()): print("  total",k,v)
    for k,v in sorted(bad.items(), key=lambda kv:(kv[0][0],kv[0][1],-kv[1])):
        print(v,k); 
        if who=="head" or len(sys.argv)>2: print("      e.g.", ex[k][0], ex[k][3:11])
