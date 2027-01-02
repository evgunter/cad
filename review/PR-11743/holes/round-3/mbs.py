import sys
def L(f): return {(a:=l.rstrip("\n").split("\t"))[1]:a for l in open(f)}
o,n=L("mb.old.tsv"),L(sys.argv[1]); T={}
for l in open("mb.list"):
    f,off,sec,sine,k=l.split("\t"); k=k.strip()
    if f not in n: continue
    s,e,at,A=f[3:-5].split("-"); r=T.setdefault((s,e,k,at),[sine,[]]); r[0]=sine
    r[1].append(f"{A}:{'old '+o[f][0] if f in o else '?'}>{n[f][0]}({off},{sec})")
    if n[f][0]=="ERR" and float(off)<=1 or n[f][0]=="OK" and float(off)>1: print("!!",f,off,sec,sine,k,n[f][-1][13:330])
for k,v in sorted(T.items()): print(*k,"sine",v[0]," ".join(v[1]))
