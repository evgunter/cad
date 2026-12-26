"""big.py <seed> <n> <jobs> <out>: bosses and pockets on the face; a clear one that refuses is tried again in place, and with its sides along the axes"""
import os; os.environ['BIG']='1'
from rp import *
def job2(sd):
    q=job(sd); s,j,D,w,T=q; x=[]
    if j=='clear' and w[:3]=='REF':
        for nm,ch_ in(('upright',dict(pose=None)),('axes',dict(pose=None,sq=1)),('turned',dict(pose=True))):
            u=dict(s,**ch_)
            if ch_.get('sq'):
                c=sum(complex(*p) for p in s['foot'])/4; h=abs(complex(*s['foot'][0])-c)/math.sqrt(2)*.9; u['foot']=[(c.real+a*h,c.imag+b*h) for a,b in((-1,-1),(1,-1),(1,1),(-1,1))]
            v=go(u,True); x.append((nm,'+' if v[0]=='OK' else re.sub(r'(refused )?at .*?: ','',str(v[1]))[14:80]))
    return q,x
if __name__=='__main__':
    a,n,jn=map(int,sys.argv[1:4])
    with X(jn) as x, open(sys.argv[4],'w') as f:
        for q in x.map(job2,range(a,a+n)): f.write(repr(q)+'\n'); f.flush()
