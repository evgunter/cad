import sys,struct,collections
from mpmath import mp,mpf
mp.dps=33
def d(w): return mpf(struct.unpack('<d',struct.pack('<Q',int(w,16)))[0])
def faces(path):
    f={}
    for l in open(path):
        w=l.split()
        if not w: continue
        if w[0]=='F': f={'id':w[1]}
        elif w[0]=='T': f['T']=[mpf(x) for x in w[1:]]
        elif w[0]=='R': f['R']=(int(w[1]),int(w[2]))
        elif w[0]=='END': yield f
        elif w[0] in('f64','clo','qua'): f[w[0]]= [d(x) for x in w[2:6]]+w[6:7] if w[1]=='OK' else w[2]
def truth(f,along):
    i1,om,st,vx,vy,vz,ln,M,off,ox,oy,oz,a,c=f['T']; s=1 if along else -1
    om=(s*om)%(4*mp.pi); area=a*a*(M*om-s*i1); flux=a*a*c*om+s*st+s*(vx*ox+vy*oy+vz*oz)
    return area,s*flux,ln,off,om,a,c,mp.sqrt(ox*ox+oy*oy+oz*oz)
def check(f,along):
    """per reader: (miss in ulps of the record, half widths off the middle, width) of area and flux"""
    ar,fl,ln,off,om,a,c,far=truth(f,along); k=c/a; big=max(a,c); e=mpf(2)**-52
    ulp=[(far+big)*e*big/min(k,1),(far+big)**2*e*big/min(k,1)]
    out={'truth':(ar,fl,ln,off,om)}
    for r in('clo','qua'):
        g=f[r]
        if isinstance(g,str): out[r]=g; continue
        o=[]
        for (lo,hi),t,u in (((g[0],g[1]),ar,ulp[0]),((g[2],g[3]),fl,ulp[1])):
            o.append((float(max(lo-t,t-hi)/u),float(abs(t-(lo+hi)/2)/((hi-lo)/2)) if hi>lo else 0,float((hi-lo)/u),float(max(lo-t,t-hi)),float(hi-lo)))
        out[r]=o
    g=f['f64']
    out['f64']=g if isinstance(g,str) else [(float(abs(g[0]-ar)/ulp[0]),float(abs(g[0]-ar))),(float(abs(g[1]-fl)/ulp[1]),float(abs(g[1]-fl)))]
    return out
