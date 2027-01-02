import prism,numpy as np
from st import cev
t=open('tp.py').read(); u=1e-6; i=t.index("C=loop()"); j=t.index("put('cross-in',C"); k=t.index("def loop")
exec("dens=lambda C,ts:cev(C,np.atleast_1d(np.asarray(ts,float)))[0]\n"+t[k:i]+t[i:j],globals())
for n,(x,y) in dict(exact_in1=(a-1000*u/sp,a),exact_out2=(b,b+1000*u/sp),exact_loopless=(.02,a)).items():
    print(n,prism.prism('tpf/%s.step'%n,C,x,y,u))
