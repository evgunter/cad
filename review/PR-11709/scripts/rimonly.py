import sys,re
t=open(sys.argv[1]).read()
o={int(a):int(b) for a,b in re.findall(r"#(\d+) = ORIENTED_EDGE\('', \*, \*, #(\d+)",t)}
def f(m):
    ids=[int(x) for x in re.findall(r'#(\d+)',m[2])]; es=[o[i] for i in ids]
    keep=[i for i in ids if es.count(o[i])==1]
    return m[1]+'('+', '.join('#%d'%i for i in keep)+'));'
t=re.sub(r"(#\d+ = EDGE_LOOP\('', )\(([^)]*)\)\);",f,t)
open(sys.argv[2],'w').write(t)
