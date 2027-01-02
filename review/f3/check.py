"""Hold answers to what the cases should be. check.py want.json answers"""
import sys,json,collections
want=json.load(open(sys.argv[1])); got=collections.defaultdict(dict)
for l in open(sys.argv[2],errors="replace"):
    p=l.rstrip("\n").split("|")
    if len(p)>=3: got[p[0]][p[1]]=p[2]
bad=0;ref=collections.Counter();n=collections.Counter();refk=collections.defaultdict(list)
def cry(l,s):
    global bad; bad+=1
    if bad<int(__import__("os").environ.get("M","40")): print("BAD",l,s,"::",want[l]["say"])
for l,w in want.items():
    g=got.get(l)
    if not g: n["absent"]+=1; continue
    if "SETUP" in g: n["setup"]+=1; ref["SETUP "+g["SETUP"][:110]]+=1; continue
    v={}
    for op in("uni","sub","rsub","int"):
        s=g.get(op)
        if s is None: cry(l,"no "+op); continue
        if "PANIC" in s: cry(l,op+" "+s[:200])
        elif s.startswith("ERR"): n["ERR"]+=1; ref[s[4:110].split("{")[0]]+=1; refk[l].append(op+" "+s[:230])
        elif s.startswith("EMPTY"): v[op]=(0.,0.); n["EMPTY"]+=1
        else:
            n["OK"]+=1
            if "INVALID" in s or "MASS" in s: cry(l,op+" "+s[:300]); continue
            t=s.split(); v[op]=(float(t[1]),float(t[2]))
        if " mc:" in s:
            b,a=s.split(" mc:")[1].split("/")
            n["points"]+=int(a)
            if int(b): cry(l,f"{op} points {b}/{a}")
    if not w["A"]:
        if len(v)==4:
            n["added"]+=1
            if abs(v["uni"][0]-v["sub"][0]-v["rsub"][0]-v["int"][0])>sum(x[1] for x in v.values())+1e-9*v["uni"][0]: cry(l,f"does not add up {v}")
        if len(refk[l]) in(1,2,3): n["some ops refused"]+=1
        continue
    tot=w["A"]+w["B"]; I=w["I"]; e=w["eps"];  slop=3e-12*tot
    exp={} if I is None else dict(uni=tot-I,sub=w["A"]-I,rsub=w["B"]-I,int=I)
    for op,(x,p) in v.items():
        if op in exp:
            s=(3e-11*max(w["A"],w["B"]) if op!="int" else 1e-7*I+1e-13*w["A"])+w.get("loose",0)*w["A"]
            if abs(x-exp[op])>p+s: cry(l,f"{op} {x!r} want {exp[op]!r} pad {p:.2g}")
            else: n["measured"]+=1
    if "int" in v:
        for op,a,b in(("uni",tot,-1),("sub",w["A"],-1),("rsub",w["B"],-1)):
            if op in v and abs(v[op][0]-(a+b*v["int"][0]))>v[op][1]+v["int"][1]+1e-9*tot: cry(l,f"{op} does not add up: {v[op][0]!r} {a} {v['int'][0]!r}")
    k=w["k"]
    if k!=-9999:
        for op in("uni","int"):
            s=g.get(op,"")
            if s.startswith("ERR"): n[f"refused |k|{'<=1' if abs(k)<=1 else '<10' if abs(k)<10 else '>10'}"]+=1
        if "int" in v:
            e0=g["int"].startswith("EMPTY")
            if k>=-1 and not e0: cry(l,"shares though it only touches")
            if k<=-10 and e0: cry(l,"empty though cut")
        u=g.get("uni","")
        if u.startswith("OK"):
            t="touch" in u
            if t and abs(k)>10: cry(l,"a touch told at a gap")
            if not t and abs(k)<=1: cry(l,"no touch told")
    if len(refk[l])not in(0,4): n["some ops refused"]+=1; 
    if n["some ops refused"]<4 and len(refk[l])in(1,2,3): print("PART",l,w["say"],refk[l],[o for o in v])
print("bad",bad,dict(n)); 
for s,c in ref.most_common(14): print("  ",c,s)
if len(sys.argv)>3:
    for l in list(refk)[:int(sys.argv[3])]: print(l,want[l]["say"],refk[l][0])
