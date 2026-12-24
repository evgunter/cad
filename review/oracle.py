"""Samples each dumped wall's stored spline against its described surface in
80-bit floats, and reads the worst distance against the certificate."""
import json, sys
import numpy as np
from concurrent.futures import ProcessPoolExecutor
L = np.longdouble
def basis(kn, p, t):
    kn = np.array(kn, L); n = len(kn)-p-1
    k = np.clip(np.searchsorted(kn, t, side='right')-1, p, n-1)
    B = np.zeros((len(t), p+1), L); B[:,0] = 1
    for d in range(1, p+1):
        N = np.zeros_like(B)
        for r in range(d):
            hi = kn[k+r+1]; lo = kn[k+r+1-d]; tmp = B[:,r]/(hi-lo)
            N[:,r] += (hi-t)*tmp; N[:,r+1] = (t-lo)*tmp
        B = N
    return k, B
def cross(a,b): return np.cross(a,b)
def one(line):
    d = json.loads(line); A = lambda x: np.array(x, L)
    o,w,u = A(d['o']),A(d['w']),A(d['u']); v = cross(w,u)
    P = A(d['net']).reshape(d['nu'],d['nv'],3) - o     # exact enough: 64-bit mantissa
    rng = np.random.default_rng(d['case'])
    nsu = d['nu']-5; nsv = d['nv']-5
    # dense over a few spans of u and v, ends included
    us = np.concatenate([np.linspace(0,1,2),rng.random(60),(rng.integers(0,nsu,40)+rng.random(40))/nsu, np.linspace(0,1./nsu,15), 1-np.linspace(0,1./nsu,15)]).astype(L)
    end = d['kv'][-1]
    vs = np.concatenate([np.linspace(0,1,2),rng.random(150),np.linspace(0,1./nsv,15),1-np.linspace(0,1./nsv,15)]).astype(L)
    ku,Bu = basis(d['ku'],5,us); kv,Bv = basis(d['kv'],5,vs*L(end))
    # nu x nv net -> samples
    row = sum(Bu[:,i][:,None,None]*P[ku-5+i] for i in range(6))
    S = sum(Bv[:,j][None,:,None]*row[:,kv-5+j] for j in range(6))
    a,b = map(L,d['span']); t = a+(b-a)*us
    c = d['curve']
    if c['k']=='line': C = (A(c['o'])-o)[None]+t[:,None]*A(c['d'])
    else:
        cu,cw = A(c['u']),A(c['w']); cv = cross(cw,cu)
        C = (A(c['o'])-o)[None]+L(c['r'])*(np.cos(t)[:,None]*cu+np.sin(t)[:,None]*cv)
    x,y,z = C@u, C@v, C@w
    tau = 8*np.arctan(L(1)); h = vs*L(d['rise'])
    ph = tau/L(d['climb'])*(h[None]-z[:,None])
    X = x[:,None]*np.cos(ph)-y[:,None]*np.sin(ph); Y = x[:,None]*np.sin(ph)+y[:,None]*np.cos(ph)
    T = X[...,None]*u+Y[...,None]*v+h[None,:,None]*w
    e = np.sqrt(((S-T)**2).sum(-1)).max()
    return d['name'],d['case'],float(e),d['cert'],d['nu'],d['nv']
if __name__=='__main__':
    with ProcessPoolExecutor(3) as ex: out = list(ex.map(one, open(sys.argv[1]), chunksize=1))
    bad = [r for r in out if r[2] > r[3][3]]
    ratio = [r[2]/r[3][3] for r in out]
    print(len(out),'walls; worst/certified max',max(ratio),'median',float(np.median(ratio)),'net',max(r[4]*r[5] for r in out))
    for r in bad: print('BROKEN',r)
    for n in sorted({r[0] for r in out}): print(n, max(r[2]/r[3][3] for r in out if r[0]==n), min(r[2]/r[3][3] for r in out if r[0]==n))
