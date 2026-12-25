import math
from orc import *
def port(loops,size):
    """closing.rs's readings at k=1; all sides requested. returns min margin (positive=open)"""
    S=[]
    for li,o in enumerate(loops):
        n=len(o); base=len(S)
        for i in range(n):
            s=side(o,i); a,b=o[i][:2],o[(i+1)%n][:2]
            S.append(dict(s=s,I=inset(s,size),at=(a,b),ends=((li,i),(li,(i+1)%n)),n=base,m=n,i=i))
    def tang(o1,o2,p): a,b=dirat(o1,p),dirat(o2,p); return a[0]*b[0]+a[1]*b[1]>1-1e-9
    for x in S:
        p=S[x['n']+(x['i']-1)%x['m']]; q=S[x['n']+(x['i']+1)%x['m']]
        x['meets']=('S' if tang(p['s'],x['s'],x['at'][0]) else S.index(p), 'S' if tang(x['s'],q['s'],x['at'][1]) else S.index(q))
    if not any(m!='S' for x in S for m in x['meets']): return None
    def crossing(a,b,v):
        if a[0]=='A' and b[0]=='L': a,b=b,a
        if a[0]=='L' and b[0]=='L': return None
        if a[0]=='L':
            out=(-a[3][0],-a[3][1]); c=b[1]; h=(a[1][0]-c[0])*out[0]+(a[1][1]-c[1])*out[1]; r=b[2]
            ac=a[2]; f=c; al=out; less,more=r-h,r+h
        else:
            f=a[1]; dx,dy=b[1][0]-f[0],b[1][1]-f[1]; d=math.hypot(dx,dy); al=(dx/d,dy/d); ac=(-al[1],al[0]); r1,r2=a[2],b[2]
            less=(r1+r2-d)*(d-r1+r2)/(2*d); more=(d+r1-r2)*(d+r1+r2)/(2*d)
        g=math.copysign(1,(v[0]-f[0])*ac[0]+(v[1]-f[1])*ac[1]); return f,al,(ac[0]*g,ac[1]*g),less,more
    def pts(c):
        f,al,ac,l,m=c; a=(m-l)/2; h=math.sqrt(max(l,0)*max(m,0)); on=(f[0]+al[0]*a,f[1]+al[1]*a)
        return (on[0]+ac[0]*h,on[1]+ac[1]*h),(on[0]-ac[0]*h,on[1]-ac[1]*h)
    def foot(i,e):
        x=S[i]; v=x['at'][e]; m=x['meets'][e]
        if m=='S': d=dirat(x['s'],v); return (v[0]-d[1]*size,v[1]+d[0]*size)
        a,b=x['I'],S[m]['I']; c=crossing(a,b,v)
        if c is None: return meet(a,b,v)
        if c[3]<0 or c[4]<0: return None
        return pts(c)[0]
    def past(i,p,q):
        s=S[i]['I']
        if s[0]=='L': return (q[0]-p[0])*s[2][0]+(q[1]-p[1])*s[2][1]
        return ang(s,p,q)*s[3]*s[2]
    def length(i):
        a,b=foot(i,0),foot(i,1)
        if a is None or b is None: return None
        s=S[i]['I']
        if s[0]=='L': return past(i,a,b)
        return abs(s[4])*s[2]-past(i,S[i]['at'][0],a)-past(i,b,S[i]['at'][1])
    def crossed(i,j):
        a,b=S[i],S[j]; sh=[e for e in (0,1) if a['ends'][e] in b['ends']]
        if len(sh)==2 or (len(sh)==1 and a['meets'][sh[0]]=='S'): return None
        v=a['at'][sh[0] if sh else 0]; c=crossing(a['I'],b['I'],v)
        if c:
            if c[3]<0 or c[4]<0: return None
            P=pts(c)[1 if sh else 0:]
        else:
            if sh: return None
            sl=a['I'][2][0]*b['I'][3][0]+a['I'][2][1]*b['I'][3][1]
            if sl==0: return None
            P=[meet(a['I'],b['I'],v)]
        def within(i,p):
            f=foot(i,0),foot(i,1)
            if None in f: return None
            x,y=past(i,f[0],p),past(i,p,f[1])
            if S[i]['I'][0]=='L': return min(x,y)
            L=length(i); return max(min(x,L-x),min(y,L-y))
        out=[]
        for p in P:
            u,w=within(i,p),within(j,p)
            if u is None or w is None: return None
            out.append(min(u,w))
        return max(out)
    r=[length(i) for i in range(len(S))]
    miss=any(x is None for x in r)
    r=[x for x in r if x is not None]
    for i in range(len(S)):
        for j in range(i):
            c=crossed(i,j)
            if c is not None: r.append(-c)
    return (min(r) if r else 9, miss)
if __name__=='__main__':
    import json
    for f in ('A','R1'):
        for n,m in json.load(open(f+'.json')).items():
            row=[]
            loops=[[tuple(v) for v in o] for o in m['loops']]
            for k in (.3,.7,.95,.999,1.001,1.05,1.2,1.5,2,2.5,3):
                try: p=port(loops,m['lim']*k)
                except Exception as e: p=repr(e)[:30]
                row.append((k,p))
            bad=[(k,p) for k,p in row if p is not None and (isinstance(p,str) or ((p[0]>1e-9 and not p[1])!=(k<1)))]
            if row[0][1] is None: print(n,'UNREAD')
            elif bad: print(n,round(m['lim'],4),bad)
