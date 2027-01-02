import sys,collections
b={};lab={};m=collections.defaultdict(list)
def key(s):
    t=s.split()
    if s.startswith("OK"): return ("OK",t[3],t[4],"touch" if "touch" in s else "0")
    return (t[0],)
for l in open(sys.argv[1]):
    p=l.rstrip().split("|")
    if len(p)==3: b[p[0].split()[0],p[1]]=p[2]; lab[p[0].split()[0]]=p[0]
for l in open(sys.argv[2]):
    p=l.rstrip().split("|")
    if len(p)==3: m[p[0].split()[0],p[1]].append(p[2])
n=collections.Counter();bad=0
for k,s in b.items():
    n[s.split()[0]]+=1
    if s.startswith("ERR"): n["box refuses, a member answers" if any(not x.startswith("ERR") for x in m[k]) else "both refuse"]+=1; continue
    if "PANIC" in s or k[1]=="SETUP": print(k,lab[k[0]],s[:200]); continue
    for x in m[k]:
        n["members"]+=1
        if key(x)!=key(s):
            bad+=1
            if bad<12: print("PARTS",lab[k[0]],k[1],s[:120],"//",x[:200])
print("parted",bad,dict(n))
