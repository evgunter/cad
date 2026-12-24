# walls.py's one-span solid with a steep factor. usage: steep.py <out> p,f1,f2,f3 ...
import sys; 
from fractions import Fraction as F
import os; D=os.path.dirname(os.path.abspath(__file__))+'/'
src=open(D+'solid.py').read()
for a in sys.argv[2:]:
    p,*f=a.split(','); s=src.replace("[F(1),F(5,4),F(7,8)][i%3]","[F('%s'),F('%s'),F('%s')][i%%3]"%tuple(f)); g={}; exec(s,g)
    open(f"{sys.argv[1]}/steep_{p}_{'_'.join(f).replace('/','over')}.step","w").write(g['gen'](int(p),.5))
