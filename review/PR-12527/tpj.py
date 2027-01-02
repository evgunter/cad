import sys
H={};M={}
for b,D in(('head',H),('main',M)):
    try:
        for l in open(f'tp.{b}.out'): a=l.rstrip('\n').split('\t'); D[a[0]]=a[1:]
    except FileNotFoundError: pass
s=lambda a:'-' if not a else ('%.6f..%.6f%s'%(float(a[0].split()[1]),float(a[0].split()[2]),'' if a[0].split()[1:3]==a[0].split()[3:5] else ' once') if a[0][:2]=='OK' else ('TWO ' if 'VertexToOther' in a[0] else 'BACK ' if 'runs against' in a[0] else 'ERR ')+('' if 'VertexToOther' in a[0] or 'runs against' in a[0] else a[0][:110]))
for l in open('tp.truth'):
    n,a,b,pa,pb,note=l.rstrip('\n').split('\t')
    if len(sys.argv)>1 and not any(n.startswith(x) for x in sys.argv[1:]): continue
    f=lambda x:x if x in('','-') else '%.6f'%float(x)
    print(f"{n:22s} meant {f(a)}..{f(b)} | A {pa} | B {pb} | main {s(M.get(n))} | head {s(H.get(n))} {H[n][1] if n in H else ''}ms {note}")
