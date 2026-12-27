import sys,re,collections
g={}
for l in open(sys.argv[1]):
    a=l.rstrip("\n").split("\t")
    if a[0]=="GEN": g[a[1]]=a
T=collections.defaultdict(lambda:[0,0]); R=collections.Counter()
for l in open(sys.argv[2]):
    a=l.rstrip("\n").split("\t"); b,t=a[1][:-5].split("-"); T[t][a[0]!="OK"]+=1
    if a[0]=="OK":
        if a[2]!=g[b][3]: print("CENSUS",a[1],a[2],g[b][3])
        if float(a[3]) and abs(float(a[3])-float(g[b][4]))>1e-3*float(g[b][4]): print("VOL",a)
    else:
        m=re.search(r"Reading::\w+|which the kernel|description does not certify|crossing is not proved|is undecided|.{40}",a[3]); r=re.sub(r"[#\d.e-]+","",a[3][13:95]) if "-v" in sys.argv else m[0]; R[(t,r)]+=1
print({k:tuple(v) for k,v in T.items()}); 
for k,v in R.most_common(25): print(v,k)
