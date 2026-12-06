import sys, math
docs={}
for line in open(sys.argv[1]):
    f=line.rstrip('\n').split('\t')
    if f[0]!='Q6_DOC': continue
    kv=dict(x.split('=',1) for x in f[3:] if '=' in x)
    docs.setdefault((f[2],kv['ops']),(f[1],kv))
sel=[]
for (doc,_),(t,kv) in docs.items():
    n=int(kv['axes'])
    if n<1: continue
    F,G,C,D,Bs=(int(kv[k]) for k in ('us_f64','us_f64_gate','us_f64_cert','us_dual','us_base'))
    P=[int(x) for x in kv['us_passes'].split(',') if x]
    sel.append((t,n,F,G,C,D,Bs,P))
print("runs n>=1:",len(sel))
tot=dict(L=0,Llo=0,Ra=0,Rb=0,base=0,pas=0,F=0,G=0)
worst_a=worst_b=None
for t,n,F,G,C,D,Bs,P in sel:
    # tangent split uses the unseeded base run as the one-slot full run
    B_hi=F-G; B_lo=max(F-G-C,0)
    k4=max(B+4*max(Bs-B,0) for B in (B_lo,B_hi)); k4lo=min(B+4*max(Bs-B,0) for B in (B_lo,B_hi))
    L=math.ceil(n/4)*k4+G; Llo=math.ceil(n/4)*k4lo+G
    Ra=F+Bs+sum(P); Rb=Bs+sum(P)
    for k,v in (('L',L),('Llo',Llo),('Ra',Ra),('Rb',Rb),('base',Bs),('pas',sum(P)),('F',F),('G',G)): tot[k]+=v
    if F>1000:
        if worst_a is None or L/Ra>worst_a[0]: worst_a=(round(L/Ra,2),t.split('::')[-1][:60],n,F,G,Bs,P)
        if worst_b is None or L/Rb>worst_b[0]: worst_b=(round(L/Rb,2),t.split('::')[-1][:60],n,F,G,Bs,P)
    print("  n=%d F=%6d G=%6d base=%6d passes=%s (mean %.0f%% of base)  K4<=%d  L<=%d  Ra=%d (%.2f)  Rb=%d (%.2f)  %s"%(n,F,G,Bs,P,100*sum(P)/len(P)/max(Bs,1),k4,L,Ra,L/Ra,Rb,L/Rb,t.split('::')[-1][:45]))
print("SUM: F %(F)d G %(G)d base %(base)d passes %(pas)d"%tot)
print("(a) no record: left <= %d (%d)  right %d  ratio <= %.2f (%.2f)"%(tot['L'],tot['Llo'],tot['Ra'],tot['L']/tot['Ra'],tot['Llo']/tot['Ra']))
print("(b) record in hand: left <= %d (%d)  right %d  ratio <= %.2f (%.2f)"%(tot['L'],tot['Llo'],tot['Rb'],tot['L']/tot['Rb'],tot['Llo']/tot['Rb']))
print("worst (F>1ms) a:",worst_a); print("worst (F>1ms) b:",worst_b)
