import subprocess,sys,re,collections,os
from concurrent.futures import ThreadPoolExecutor
exe=sys.argv[1]; files=sys.argv[2:]
def run(f,e):
    try: o=subprocess.run([exe,f,e],capture_output=True,text=True,timeout=60,env=dict(os.environ,NOVOL="1")).stdout
    except subprocess.TimeoutExpired: return "TIMEOUT"
    return o.split("\n")[0]
def one(f):
    o=run(f,"file")
    if "SOLID" in o: return f,"imports","",""
    m=re.search(r"import with ε_in ≥ ([0-9.e+-]+) m",o)
    if not m: return f,"no value",o.split("REFUSED")[-1][:260],""
    v=m[1]; q=run(f,v)
    return f,("value works" if "SOLID" in q else "VALUE FAILS"),v,q.split("REFUSED")[-1][:260]
with ThreadPoolExecutor(3) as ex: r=list(ex.map(one,files))
print(collections.Counter(x[1] for x in r))
seen=collections.Counter()
for x in r:
    if x[1] in("no value","VALUE FAILS"):
        k=(x[1],re.sub(r"[0-9.e-]+","N",x[2] if x[1]=="no value" else x[3])[:90]); seen[k]+=1
        if seen[k]<=2: print(*x,sep=" | ")
print(seen.most_common(8))
