import sys, os, collections
root=sys.argv[1]; cnt=collections.Counter(); ex=collections.defaultdict(set)
for run in sorted(os.listdir(root)):
    ev=[]
    for fn in os.listdir(os.path.join(root,run)):
        if not fn.endswith(".log"): continue
        for line in open(os.path.join(root,run,fn), errors="replace"):
            p=line.rstrip("\n").split("\t",3)
            if len(p)==4: ev.append((p[2],p[3],p[1]))
    name = ev[0][2] if ev else run
    di=[i for i,e in enumerate(ev) if e[0]=="copy-dropped"]
    if not di: cnt["no-drop"]+=1; ex["no-drop"].add(name); continue
    i=di[0]
    # enclosing split_connect?
    a=max([j for j in range(i) if ev[j][0]=="split-begin"], default=None)
    insplit = a is not None and not any(ev[j][0] in("split-copies","slit-refused") for j in range(a,i))
    if not insplit: cnt["boolean-row"]+=1; continue
    b=next((j for j in range(i,len(ev)) if ev[j][0]=="split-begin"), len(ev))
    seg=ev[i:b]
    acc=[x for k,x,_ in seg if k=="accounted"]
    if any(k=="slit-refused" for k,_,_ in seg): res="slit-refused"
    elif not acc: res="no-accounted"
    elif acc[0]=="ok": res="ACCEPTED"
    elif "CellUnstated" in acc[0]: res="CellUnstated"
    else: res=acc[0]
    cnt[res]+=1; ex[res].add(name)
print(dict(cnt))
for r,ks in ex.items():
    if r not in("CellUnstated",): print(r, len(ks), sorted(ks))
