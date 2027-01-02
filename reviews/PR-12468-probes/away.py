from lib import *
def prog(x0,y0,n,step,slope,rise):
    L=math.hypot(x0,y0)
    p=[f'P {x0} {y0}',f'W {-x0} {-y0}',f'L {L!r}',f'W 1 {slope!r}',f'L {step!r}']
    for _ in range(n-1): p+=['T',f'L {step!r}']
    return p+['T',f'Y {rise!r}']
for eps in ['1e-9','1.37e-12']:
  for args in [(-600.037,-600.037,200,0.01,1e-3,0.01),(-600.037,-600.037,1000,0.01,1e-3,0.02),(-600.037,-600.037,1000,0.01,1e-4,0.01),(-600.037,-600.037,5000,0.002,1e-3,0.02),(-60.037,-60.037,1000,0.01,1e-4,0.01),(-600.037,-600.037,100,0.05,1e-4,0.002),(-600.037,-600.037,20,0.05,1e-4,0.002)]:
    p=prog(*args); rf=ref(p)
    print(eps,args,*['%s legs-end %.2e final %.2e'%(w,o[-2][1],o[-1][1]) if len(o:=off(rows:=run(w,[p],every=max(1,args[2]//20),eps=eps)[0],rf))>2 and rows[-1][0]!='R' else (w,rows[-1]) for w in ('base','head')],sep=' | ')
