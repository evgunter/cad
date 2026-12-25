# decided edge past sup=10 threshold: verdict monotone in the hump; and near-threshold recuts
import sys; sys.path.insert(0,'/root/.local/share/cad-work/dip-fork/d2')
from two import *
for h in (5,9,11,50): print('hump',h,read([P(0,h),P(h,5),P(5,100)])[0])
d=0
for i in range(2001):
    top=9.99+0.02*i/2000            # interior maximum near 10
    c=P(0,2*top,0)                  # max = top at 1/2
    a=read([c])[0]; b=read(list(split(c,.37)))[0]; d+=a!=b
print('recut differ with the maximum within 0.01 eps of 10 eps:',d,'of 2001')
