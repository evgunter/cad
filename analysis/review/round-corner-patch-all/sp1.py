"""special corners: named shapes and requests, volume and names"""
from rp import *
import rp
def req(V,site,r,up,mask=None,kind='fillet',pose=None,seed=3):
    s=dict(site=site,V=V,r=r,up=up,mask=mask or [True]*len(V),seed=seed,pose=pose,foot=[],t1=0,kind='x'); orc.SG[0]=1 if site in('plate','floor') else -1; orc.MASK[0]=mask
    try: S,ch=chain(V,r); T=goes((V,S,ch,orc.SG[0],up,r),1.0)*(-1 if site in('plate','mouth') else 1)
    except Exception as e: T=None
    w=go(s,False)
    return w[0]+(' '+re.sub(r'(refused )?at .*?: ','',str(w[1]))[:200] if w[0]!='OK' else ' vol %s mesh %s'%('n/a' if T is None else 'ok' if abs(w[1]-T)<1e-6 else 'OFF %.7f %.7f'%(w[1],T),w[2]))
tear=[(1.2,0,0),(.2,.6,1.4),(.2,-.6,0)]
if __name__=='__main__':
    h=[(1,0,1.0),(-1,0,0)]
    for nm,V,ups in(('half',h,([0],[1],[0,1])),('lens',[(1,0,.5),(-1,0,.5)],([0],[1],[0,1])),('uneven lens',[(1,0,.9),(-1,0,.2)],([0,1],)),('teardrop',tear,([0],[1],[0,1,2])),('one-arc tear',[(1.2,0,0),(.25,.62,1.3),(.25,-.62,0)],([0],)),('horn',[(1,0,.8),(-1,0,-.45),(.2,.25,0)],([0],[1],[0,1]))):
        for site in('plate','floor'):
            for up in ups: print(nm,site,up,req(V,site,.08,up),flush=True)
