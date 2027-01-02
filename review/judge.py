"""usage: judge.py faces.txt read.txt   Holds what the kernel read to the oracle."""
import sys,multiprocessing as mpc
from oracle import *
faces=parse(sys.argv[1]); reads={}
for line in open(sys.argv[2]):
    t=line.split(None,1)
    if t[0]=='face': cur=reads.setdefault(t[1].strip(),{})
    else: cur[t[0]]=t[1].strip()
def one(i):
    f=faces[i]; r=reads[f.name]; msg=[]
    if all('ERR' in r[x] for x in r): return f.name,None,'against=%s '%f.against+' | '.join(r[x][:60] for x in('f64','cert','d64'))
    val=measure(f,mpf(0)); rt=rates(f)
    a,p=f.a[0],f.p[0]; size=a*max(a,p); arm=max(a,p)+max(abs(c[0]) for c in f.c)
    sz=[size,size*arm]; out={}
    num=lambda s:[mpf(float(x)) for x in s.split()]
    for k,s in r.items():
        if 'ERR' in s: msg.append(k+' '+s[:90]); continue
        v=num(s)
        if k=='f64': out['f64 v']=max(abs(v[j]-val[j])/sz[j] for j in(0,1)); f64=v
        if k=='d64':
            out['d64 v']=max(abs(v[2*j]-val[j])/sz[j] for j in(0,1))
            out['d64 ra'],out['d64 rf']=[abs(v[2*j+1]-rt[j])/sz[j] for j in(0,1)]
        if k in('iv','cert'): out[k+' out']=max(max(v[2*j]-val[j],val[j]-v[2*j+1],0)/sz[j] for j in(0,1))
        if k=='div':
            pts=[mpf(0)] if f.w==0 else [mpf(f.w)*x for x in(-1,mpf(-.5),0,mpf(.5),1)]
            for s_ in pts:
                vv=val if s_==0 else measure(f,s_); rr=rt if s_==0 else rates(f,s_)
                for j in(0,1):
                    lo,hi,dl,dh=v[4*j:4*j+4]
                    out['div v out']=max(out.get('div v out',0),max(lo-vv[j],vv[j]-hi,0)/sz[j])
                    out[f'div r out{j}']=max(out.get(f'div r out{j}',0),max(dl-rr[j],rr[j]-dh,0)/sz[j])
                    out[f'div r wid{j}']=(dh-dl)/sz[j]
    if ('ERR' in r['d64'])!=('ERR' in r['cert']): msg.append('DUAL/CERT DISAGREE '+r['d64'][:60]+' | '+r['cert'][:60])
    if 'ERR' not in r['f64'] and 'ERR' not in r['d64']:
        a_=r['f64'].split(); b=r['d64'].split()
        if a_[0]!=b[0] or a_[1]!=b[2]: msg.append('f64!=d64 value')
    if 'ERR' not in r['iv'] and 'ERR' not in r['div'] and f.w==0:
        a_=r['iv'].split(); b=r['div'].split()
        if a_!=[b[0],b[1],b[4],b[5]]: msg.append('iv!=div value')
    return f.name,{k:float(x) for k,x in out.items()},'; '.join(msg)
if __name__=='__main__':
    worst={}
    with mpc.Pool(2) as pool:
        for n,out,msg in pool.imap(one,range(len(faces))):
            if out is None: print('REF',n,msg,flush=True); continue
            print(n,' '.join(f'{k}={v:.1e}' for k,v in out.items()),msg,flush=True)
            for k,v in out.items():
                if v>worst.get(k,(0,))[0]: worst[k]=(v,n)
    for k,v in worst.items(): print('WORST',k,v)
