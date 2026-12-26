from gen import *
# the run is one face with one seam at the front (angle 0), through a branch A;
# B leaves at the back, its infinite wall across the seam's line counted 2 before and 0 after
r,R,t=.006,.01,.001
lo,hi=math.asin((r-t)/(R-t)),math.asin(r/R)
for k,f in enumerate((.3,.6)):
  for hB in (0,):
    dl=lo+(hi-lo)*f
    for sp in (0.3,1.1):
        print(line(f"farA{k}-{sp}","ns",t,rod(R,.03,0,0.0),branch(r,2,sp,0,(0,0,-.013)),branch(r,2,.5,P+dl,(0,0,.013))))
# control: B turned well away
print(line("farCtl","ns",t,rod(R,.03,0,0.0),branch(r,2,.3,0,(0,0,-.013)),branch(r,2,.5,P+1.2,(0,0,.013))))
# the same with a small bore A
print(line("farBore","ns",t,rod(R,.03,0,0.0),hole(.0025,2,.3,s=(0,0,-.013)),branch(r,2,.5,P+lo+(hi-lo)*.5,(0,0,.013))))
