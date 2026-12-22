import subprocess,re,sys
def load(p,inc):
    o=subprocess.run(['callgrind_annotate','--inclusive='+inc,'--show-percs=no',p,'--threshold=99.9'],capture_output=True,text=True).stdout; d={}
    for l in o.splitlines():
        m=re.match(r'\s*([\d,]+)\s+(\S*?):(.*)',l)
        if m:
            f=re.sub(r"\s*\[.*$",'',m[3]); f=re.sub(r"'\d+$",'',f); v=int(m[1].replace(',',''))
            d[f]=max(d.get(f,0),v) if inc=='yes' else d.get(f,0)+v
    return d
inc=sys.argv[3]; a,b=load(sys.argv[1],inc),load(sys.argv[2],inc)
for f in sorted(set(a)|set(b),key=lambda f:-(b.get(f,0)-a.get(f,0)))[:int(sys.argv[4])]: print(f'{(b.get(f,0)-a.get(f,0))/1e6:+9.1f}M {a.get(f,0)/1e6:8.1f} -> {b.get(f,0)/1e6:8.1f}  {f[:150]}')
