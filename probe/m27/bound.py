import sys, math
docs={}
for line in open(sys.argv[1]):
    f=line.rstrip('\n').split('\t')
    if f[0]!='Q6_DOC': continue
    kv=dict(x.split('=',1) for x in f[3:] if '=' in x)
    docs.setdefault((f[2],kv['ops']),(f[1],kv))
rows=[]
for (doc,_),(t,kv) in docs.items():
    n=int(kv['axes'])
    F,G,C,D,M=(int(kv[k]) for k in ('us_f64','us_f64_gate','us_f64_cert','us_dual','us_dual_mint'))
    rows.append((t,doc,n,F,G,C,D,M))
allr=rows
print("all runs",len(allr),"Σ F %d G %d C %d D %d M %d"%tuple(sum(r[i] for r in allr) for i in range(3,8)))
sel=[r for r in rows if r[2]>=1]
print("runs with n>=1:",len(sel))
SL=SR=SLlo=0; worst=None
for t,doc,n,F,G,C,D,M in sel:
    B_hi=F-G; B_lo=max(F-G-C,0)
    # four-slot upper bound: max over B in [B_lo,B_hi] of B+4*max(D-B,0)
    k4=max(B+4*max(D-B,0) for B in (B_lo,B_hi))
    k4_lo=min(B+4*max(D-B,0) for B in (B_lo,B_hi))
    L=math.ceil(n/4)*k4+G; Llo=math.ceil(n/4)*k4_lo+G; R=F+n*D
    SL+=L; SR+=R; SLlo+=Llo
    rr=L/R
    if worst is None or rr>worst[0]: worst=(rr,t,doc[11:20],n,F,G,C,D,L,R)
    print("  n=%d F=%7d G=%7d C=%6d D=%7d  B∈[%d,%d] tangent∈[%d,%d]  K4≤%d  left≤%d right=%d ratio≤%.2f  %s"%(n,F,G,C,D,B_lo,B_hi,D-B_hi,D-B_lo,k4,L,R,rr,t.split('::')[-1][:50]))
print("SUM left ≤ %d (with the other end of B: %d)   right %d   ratio ≤ %.3f (%.3f)"%(SL,SLlo,SR,SL/SR,SLlo/SR))
print("worst run",worst)
