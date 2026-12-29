"""the panic in two steps, and with fewer parts"""
import sys; sys.argv=['x','none']
from zn_gen import *
s=lambda o=0.:[rod('a',(0,0,0),Z,0,.5,3.,X),box('b',(o,-.6,0),Y,30,.5,.5,1.2,X),ball('c',(0,0,0),.7,Z,0,X)]
for n,a in (('joined',['U p c a','U =Upb p b']),('joined_cut',['U p c a','S =Spb p b']),('joined_met',['U p c a','I =Ipb p b']),('post_less',['U p c a','S =Sbp b p']),('post_first',['U p c a','U =Ubp b p']),('drilled_joined',['S p c a','U =Upb p b']),('drilled_cut',['S p c a','S =Spb p b']),('ball_only',['U =Ucb c b']),('ball_cut',['S =Scb c b']),('rod_only',['U =Uab a b'])):
    scene('p3_'+n,s(),a)
for n,o in (('1',1.),('02',.2)): scene('p3_off'+n,s(o),['U p c a','U =Upb p b'])
print('\n'.join(out))
