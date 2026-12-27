import glob,collections,re
def rd(f):
    d={}
    for l in open(f):
        p=l.rstrip('\n').split(' ',2)
        if len(p)==3 and '/' in p[0] and p[0] not in('ORDER','VOLBAD'): d[p[0],p[1]]=p[2]
        elif l.startswith('VOLBAD'): d['VOLBAD',l]=''
    return d
C=collections.defaultdict(collections.Counter); L=[]; 
for f in sorted(glob.glob('o6/*.base')):
    fam=f[3:].split('.')[0]; A,B=rd(f),rd(f[:-4]+'head')
    for k in sorted(A.keys()|B.keys()):
        if k[0]=='VOLBAD':
            if (k in A)!=(k in B): L.append(('VOLBAD','head' if k in B else 'base',k[1][:120]))
            continue
        a,b=A.get(k),B.get(k)
        if a is None or b is None: C[fam]['step absent on '+('base' if a is None else 'head')]+=1; continue
        C[fam]['ops']+=1; a0,b0=a.split()[0],b.split()[0]
        if a==b: continue
        t=a0+'->'+b0
        if a0==b0=='BODY': t='same shape, other cells' if a.split()[1].split('/')[0]==b.split()[1].split('/')[0] else 'OTHER BODY'
        C[fam][t]+=1
        if t in('BODY->ERR','EMPTY->ERR','OTHER BODY','ERR->EMPTY') or 'PANIC' in t or 'PartingReread' in b or 'MaterialOverlaps' in b: L.append((t,*k,a[:100],'=>',b[:130]))
for f,c in C.items(): print(f,dict(c))
print(len(L)); [print(*l) for l in L[:60]]
