"""a rod of unequal arcs turned in steps of ten degrees; the other rod at 0 or 45"""
import sys; sys.argv=['x','none']
from zn_gen import *
for nm,ds in (('100',(100,260)),('60',(60,300)),('3',(50,130,180)),('sym',(90,180,90))):
    for ty in (0,45):
        for t in range(0,360,10):
            scene(f'arcs{nm}-{ty}_{t}',[f"arcs a {fr(frame_z((0,0,-2.),Z,t,X))} 4.0 0.6 {' '.join(map(str,ds))}",rod('b',(0,0,0),Y,ty,.6,4.4,X)],['I =Iab a b','I =Iba b a'])
print('\n'.join(out))
