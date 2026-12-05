import sys,re,itertools
# usage: leafpts.py out-file... ; prints "mask o0 o1 o2" lines: centre and corners of every certified leaf
for f in sys.argv[1:]:
    cur=[]
    for l in open(f):
        if l.startswith('[p2-leaf]'): cur.append(l); continue
        m=re.match(r'P2E mask (\d+) half ([0-9.]+): receipt',l)
        if not m: continue
        mask=m.group(1)
        for c in cur:
            if not c.rstrip().endswith('CERTIFIED'): continue
            iv=[(float(a),float(b)) for a,b in re.findall(r'=\[([^,]+),([^\]]+)\]',c.split('\t')[0])]
            pts=[[0.5*(a+b) for a,b in iv]]+[list(p) for p in itertools.product(*iv)]
            for p in pts:
                full=[0.0,0.0,0.0]; k=0
                for i in range(3):
                    if mask[i]=='1': full[i]=p[k]; k+=1
                print(mask,*full)
        cur=[]
