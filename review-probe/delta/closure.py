import re, os, sys, collections
root="crates/sweep/tests"
fnre=re.compile(r'\bfn\s+([a-zA-Z_0-9]+)\s*(?:<[^{;]*?>)?\s*\(')
defs=collections.defaultdict(list)  # name -> [(file, body)]
def parse(path):
    s=open(path, errors="replace").read()
    for m in fnre.finditer(s):
        i=s.find('{', m.end())
        semi=s.find(';', m.end())
        if i<0 or (0<=semi<i and s[m.end():semi].count('(')==s[m.end():semi].count(')') and '{' not in s[m.end():semi]): continue
        d=0; j=i
        while j<len(s):
            c=s[j]
            if c=='{': d+=1
            elif c=='}':
                d-=1
                if d==0: break
            j+=1
        defs[m.group(1)].append((path, s[i:j+1]))
for dp,_,fs in os.walk(root):
    for f in fs:
        if f.endswith(".rs"): parse(os.path.join(dp,f))
seed=re.compile(r'(?<![a-zA-Z_0-9])split\s*\(|splitting::split|plane_section|split_reduce|split_through_the_join|split_direct|\.split_at\b(?!\()')
seed=re.compile(r'(?<![a-zA-Z_0-9.])split\s*\(|splitting::split|plane_section|split_reduce|split_through_the_join|split_direct')
ident=re.compile(r'\b([a-zA-Z_][a-zA-Z_0-9]*)\s*(?:::<[^>]*>)?\s*\(')
memo={}
def reaches(name, file, stack=()):
    key=(name,file)
    if key in memo: return memo[key]
    if key in stack: return False
    cands=[b for (p,b) in defs.get(name,[]) if p==file] or [b for (p,b) in defs.get(name,[]) if "/common/" in p]
    r=False
    for b in cands:
        if seed.search(b): r=True; break
        for callee in set(ident.findall(b)):
            if callee!=name and callee in defs:
                # same file or common only
                for (p,_) in defs[callee]:
                    if p==file or "/common/" in p:
                        if reaches(callee, p, stack+(key,)): r=True; break
            if r: break
        if r: break
    memo[key]=r; return r
hits=[]
for t in open(sys.argv[1]).read().split():
    mod, fn = t.split("::")[0], t.split("::")[-1]
    path=os.path.join(root, mod+".rs")
    if not os.path.exists(path):
        print("NOFILE", t); continue
    if fn not in defs or not any(p==path for p,_ in defs[fn]):
        print("NOFN", t); hits.append(t); continue
    if reaches(fn, path): hits.append(t)
print(len(hits)); print("\n".join(hits))
