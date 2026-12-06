import sys, collections, statistics
docs={}
for line in open(sys.argv[1]):
    f=line.rstrip('\n').split('\t')
    if f[0]!='Q6_DOC': continue
    kv=dict(x.split('=',1) for x in f[3:])
    key=(f[2],kv['ops'])
    docs.setdefault(key,(f[1],kv))
print("distinct runs",len(docs), "distinct doc ids", len({k[0] for k in docs}))
F=G=D=0; rows=[]
for (doc,_),(t,kv) in docs.items():
    f=int(kv['us_f64']); g=int(kv['us_f64_gate']); d=int(kv['us_dual'])
    F+=f; G+=g; D+=d; rows.append((f,g,d,t.split('::')[0],doc[11:20],int(kv['dual_failed']),int(kv['free_vars']),int(kv['axes'])))
print("sum us: f64 %d (gate %d = %.0f%%, f64 w/o gate %d)  dual %d"%(F,G,100*G/F,F-G,D))
print("ratio dual/f64 %.2f   dual/(f64-gate) %.2f"%(D/F, D/(F-G)))
r=[d/f for f,g,d,*_ in rows if f>1000]; r2=[d/(f-g) for f,g,d,*_ in rows if f-g>1000]
print("per run (f64>1ms, n=%d) dual/f64 median %.2f min %.2f max %.2f; dual/(f64-gate) median %.2f"%(len(r),statistics.median(r),min(r),max(r),statistics.median(r2)))
rows.sort(reverse=True)
for x in rows[:6]: print("  f64 %d gate %d dual %d  %s %s dual_failed=%d free=%d axes=%d"%x)
# n distribution per distinct doc id (max over runs)
n={}
for (doc,_),(t,kv) in docs.items():
    n[doc]=max(n.get(doc,(0,0)),(int(kv['axes']),int(kv['free_vars'])))
ax=[a for a,_ in n.values()]; fr=[b for _,b in n.values()]
print("docs",len(n),"toleranced axes: min %d median %s max %d"%(min(ax),statistics.median(ax),max(ax)),"hist",sorted(collections.Counter(ax).items()))
print("free vars: min %d median %s max %d"%(min(fr),statistics.median(fr),max(fr)),"hist",sorted(collections.Counter(fr).items()))
ax=[int(kv['axes']) for (t,kv) in docs.values()]; fr=[int(kv['free_vars']) for (t,kv) in docs.values()]
print("PER RUN (n=%d): axes min %d median %s max %d hist %s"%(len(ax),min(ax),statistics.median(ax),max(ax),sorted(collections.Counter(ax).items())))
print("PER RUN free vars: min %d median %s max %d; >8: %d runs; hist %s"%(min(fr),statistics.median(fr),max(fr),sum(1 for x in fr if x>8),sorted(collections.Counter(fr).items())))
