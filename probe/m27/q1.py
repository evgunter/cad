import sys, collections
eq=0; nodes=0; mism=collections.Counter(); donly=collections.Counter(); ronly=collections.Counter(); mism_ex={}
kinds=collections.Counter(); lower=0; step=0; step_n=0; per_kind=collections.defaultdict(lambda:[0,0,0])
for line in open(sys.argv[1]):
    f=line.rstrip('\n').split('\t')
    if f[0]!='Q1_NODE': continue
    nodes+=1; kind=f[4]; kinds[kind]+=1
    eq+=int(f[5].split('=')[1])
    lu=int(f[7].split('=')[1]); s=f[8].split('=')[1]
    lower+=lu
    if s!='?': step+=int(s); step_n+=1; per_kind[kind][0]+=int(s); per_kind[kind][1]+=lu; per_kind[kind][2]+=1
    for c in (f[9].split(' ') if len(f)>9 and f[9] else []):
        t,lab,n=c.split(':',2)
        if t=='MISMATCH': mism[(kind,lab)]+=1; mism_ex.setdefault((kind,lab),(f[1],f[3][:60],n))
        elif t=='DUAL_ONLY': donly[lab]+=1
        else: ronly[lab]+=1
print("nodes",nodes,"equal numbers",eq,"mismatched (kind,label) cells",sum(mism.values()))
for k,v in mism.most_common(40): print("  MISMATCH",k,v,mism_ex[k])
print("RECORD_ONLY labels",len(ronly));
for k,v in ronly.most_common(60): print("  R",k,v)
print("DUAL_ONLY labels",len(donly))
for k,v in donly.most_common(30): print("  D",k,v)
print("lower us total",lower,"step us total (timed nodes)",step,"n",step_n)
for k,(s,l,n) in sorted(per_kind.items(), key=lambda x:-x[1][0]): print("  %-14s n=%5d step_us=%10d lower_us=%9d ratio=%.2f"%(k,n,s,l,l/max(s,1)))
