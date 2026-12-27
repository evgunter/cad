from mpj import *
for l in open(sys.argv[1]):
    if '|' not in l: continue
    c=parse(l.strip()); e=c['eps']; A,B=spans(c); print(c['label'],c['ends'],c['old'][:60],c['new'][:60]); print([ (s[0],[float('%.6g'%x) for x in s[1]]) for s in c['sh']])
    r,w=judge(A,B,c['ends'],e,2000); print(r)
    S=[S50(s) for s in c['sh']]
    for k,X in enumerate(S): print('stored end off carrier end, eps:',float(abs(X.at(X.T)-X.b)/e), 'start',float(abs(X.at(M(0))-X.a)/e))
    for w,(X,O) in enumerate(((A,B),(B,A))):
        G=grid(X.T,1500); D=O.dist(X.at(G))/e
        idx=[i for i in range(1,len(G)-1) if D[i]<=D[i-1] and D[i]<=D[i+1] and D[i]<11][:6]+[0,len(G)-1]
        for i in idx:
            d,t=closest(c,w,G[i]); print(' span',w,'t=%.6g/%.6g'%(G[i],X.T),'judge %.6g'%D[i],'50 digits %.8g'%float(d/e),'other at %.6g/%.6g'%(float(t),O.T))
