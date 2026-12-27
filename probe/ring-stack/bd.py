import re,glob,collections
def d(f):
    r={}
    for t in ("\n"+open(f).read()).split("\n== ")[1:]: r[t.split("\n")[0].strip()]=t.split("\n")[1:]
    return r
C=collections.Counter(); ex=collections.defaultdict(list)
def last(ls):
    # rows of last op
    idx=[i for i,l in enumerate(ls) if re.match(r"\d+ (intersect|union|prism)",l)]
    if not idx or 'intersect' not in ls[idx[-1]] or 'FAILS' in ls[idx[-1]]: return None
    out={}; tie=0
    for l in ls[idx[-1]+1:]:
        m=re.match(r"   face \[(.*?)\] is (.*)",l)
        if m:
            pts=frozenset(m.group(1).split(", ")); out[pts]=m.group(2)
        elif l.startswith('   TIE'): tie+=1
    return out,tie
def tail(n): # top-level path end
    return 'B' if re.search(r"Fragment\(Borders",n) and not n.endswith("Merged([") and top(n) else '-'
def top(n):
    # is there Fragment(Borders at depth of the outermost path?
    i=n.index("path: [")+7; dep=0
    for j in range(i,len(n)):
        if dep==0 and n.startswith("Fragment(Borders",j): return True
        if n[j] in "([{": dep+=1
        elif n[j] in ")]}": dep-=1
        if dep<0: break
    return False
for p in sorted(glob.glob('scan*.main')):
    A,B=d(p),d(p[:-4]+'stack')
    for k in A.keys()&B.keys():
        a,b=last(A[k]),last(B[k])
        for w,x in(('main',a),('stack',b)):
            if x and len(x[0])>=2:
                s=''.join(sorted({ 'B' if top(n) else '-' for n in x[0].values()})); C[w,s]+=1
                if s!='B': ex[w].append(k)
        if a and b:
            same=set(a[0])==set(b[0]); 
            if not same: C['outline differs']+=1; ex['outl'].append(k); continue
            for f in a[0]:
                x,y=top(a[0][f]),top(b[0][f])
                if a[0][f]!=b[0][f]: C['name differs','main '+('B' if x else '-'),'stack '+('B' if y else '-')]+=1; ex['nd',x,y].append(k)
                else: C['same']+=1
for k,v in C.items(): print(v,k)
for k,v in ex.items(): print(k,len(v),sorted(set(v))[:14])
print()
def show(tags,w):
    for p in sorted(glob.glob('scan*.'+w)):
        A=d(p)
        for k in tags:
            if k in A:
                x=last(A[k])[0]; print(w,k); 
                for f,n in x.items():
                    q=[tuple(float(v) for v in re.findall(r"-?\d+\.\d+",s)) for s in f]; ys=[a for a,_ in q]; xs=[b for _,b in q]
                    print('   y %.3f..%.3f x %.3f..%.3f n%d'%(min(ys),max(ys),min(xs),max(xs),len(q)),'B' if top(n) else '-', 'M' if n.split('path: [')[1].startswith('Merged') else 'S')
S17=sorted(set(ex['stack'])); show(S17[:9],'stack'); show(['w152 intersect','w99 intersect','w269 intersect','w515 intersect','w858 intersect','w996 intersect','w1664 intersect'],'stack')
both=[]
for p in sorted(glob.glob('scan*.stack')):
    B=d(p)
    for k in B:
        x=last(B[k])
        if x and len(x[0])==2 and all(top(n) for n in x[0].values()): both.append(k)
show(both[:6],'stack')
