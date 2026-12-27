import sys
g={}
for l in open(sys.argv[1]):
    a=l.rstrip("\n").split("\t")
    if a[0]=="GEN": g[a[1]]=a
ok=bad=0
for l in open(sys.argv[2]):
    a=l.rstrip("\n").split("\t"); k=a[1].split(".")[0].split("-")[0]
    if a[0]!="OK": print(a[0],a[1],g[k][2]," ".join(a[2:])[:330]); bad+=1; continue
    ok+=1; dv=abs(float(a[3])-float(g[k][4])); lim=float(a[4])+float(g[k][5])
    if a[2]!=g[k][3] or not dv<max(5*lim,float(sys.argv[3]) if len(sys.argv)>3 else 0): print("DIFF",a[1],g[k][2],a[2],g[k][3],dv,lim)
print("ok",ok,"not",bad)
