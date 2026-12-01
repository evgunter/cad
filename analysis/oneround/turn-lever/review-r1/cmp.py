import re,sys
def load(p):
    d={}
    for l in open(p,errors='replace'):
        m=re.match(r'\s*(PASS|FAIL|LEAK|TIMEOUT|SIGABRT|SIGSEGV|FLAKY[^\[]*)\s+\[[^\]]*\]\s+\(\s*\d+/\d+\)\s+(.*)$',l)
        if m: d[m.group(2).strip()]=m.group(1).strip()
    return d
h,b=load(sys.argv[1]),load(sys.argv[2])
print("head",len(h),"base",len(b))
print("only head:",len(set(h)-set(b)));print("only base:",len(set(b)-set(h)))
for k in sorted(set(b)-set(h)): print("  -base",k)
for k in sorted(set(h)-set(b)): print("  +head",k, h[k])
for k in sorted(set(h)&set(b)):
    if h[k]!=b[k]: print("MOVED",k,"base",b[k],"head",h[k])
print("head fails:",[k for k,v in h.items() if v!='PASS'])
print("base fails:",[k for k,v in b.items() if v!='PASS'])
