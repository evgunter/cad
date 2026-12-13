import sys, mpmath as M, multiprocessing as mp
M.mp.dps = 50
u = 2.0**-53
def parse(path):
    curves=[]; cur=None
    for line in open(path):
        f=line.split()
        if f[0]=='C':
            v=list(map(float,f[2:])); cur={'A':v[0:3],'U':v[3:6],'N':v[6:9],'a':v[9],'b':v[10],'mfphase':v[11],'slo':v[12],'shi':v[13],'T':[]}; curves.append(cur)
        elif f[0]=='P': cur['c0'],cur['s0']=float(f[1]),float(f[2])
        else: cur['T'].append(list(map(float,f[1:])))
    return curves
def work(c):
    A=[M.mpf(x) for x in c['A']]; U=[M.mpf(x) for x in c['U']]; N=[M.mpf(x) for x in c['N']]
    V=[N[1]*U[2]-N[2]*U[1], N[2]*U[0]-N[0]*U[2], N[0]*U[1]-N[1]*U[0]]
    a,b,c0,s0=M.mpf(c['a']),M.mpf(c['b']),M.mpf(c['c0']),M.mpf(c['s0'])
    Anorm=M.sqrt(sum(x*x for x in A))
    res=[]; pts=[]
    for row in c['T']:
        t=M.mpf(row[0]); p=row[1:4]; d=row[4:7]; dd=row[7:10]; err=row[10:13]; az=row[13]
        ct,st=M.cos(t),M.sin(t)
        X=c0*(ct-1)-s0*st; Y=s0*(ct-1)+c0*st
        P=[A[i]+U[i]*a*X+V[i]*b*Y for i in range(3)]
        Dx=-c0*st-s0*ct; Dy=-s0*st+c0*ct
        D=[U[i]*a*Dx+V[i]*b*Dy for i in range(3)]
        DD=[U[i]*a*(-c0*ct+s0*st)+V[i]*b*(-s0*ct-c0*st) for i in range(3)]
        miss=M.sqrt(sum((M.mpf(p[i])-P[i])**2 for i in range(3)))
        Pn=M.sqrt(sum(x*x for x in P)); chord=M.sqrt(sum((P[i]-A[i])**2 for i in range(3)))
        dmiss=M.sqrt(sum((M.mpf(d[i])-D[i])**2 for i in range(3))); dn=M.sqrt(sum(x*x for x in D))
        ddmiss=M.sqrt(sum((M.mpf(dd[i])-DD[i])**2 for i in range(3)))
        rpbad=max(float(abs(M.mpf(p[i])-P[i])/err[i]) if err[i]>0 else (0.0 if M.mpf(p[i])==P[i] else float('inf')) for i in range(3))
        # azimuth of own computed point: parameter miss in metres along arc
        res.append((float(row[0]), float(miss/(u*(Pn+chord))), float(miss/(u*a)), float(dmiss/(u*(a))), float(ddmiss/(u*a)), rpbad, float(abs(M.mpf(az)-t)*c['shi']/(u*(Pn+chord))), float(Pn), float(chord)))
        pts.append(' '.join(repr(float(x)) for x in P))
    return res, pts
if __name__=='__main__':
    cs=parse(sys.argv[1])
    with mp.Pool(4) as pool: out=pool.map(work, cs, chunksize=8)
    import pickle
    pickle.dump((cs,[o[0] for o in out]), open(sys.argv[2],'wb'))
    with open(sys.argv[3],'w') as fh:
        for o in out:
            for l in o[1]: fh.write(l+'\n')
