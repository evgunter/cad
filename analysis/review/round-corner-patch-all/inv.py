import sys; from rp import *
Q=[]
for f in('rpa.out','hard.out'):
    for l in open(f):
        q=eval(l)
        if 'BASE INVALID' in q[3]: Q.append(q)
for s,j,D,w,T in Q:
    print(s['seed'],s['site'],'V',s['V'],'r %.5f'%s['r'],'up',s['up'],'T',s['T'],flush=True)
    for up,pose in((s['up'],None),(s['up'],True),([],None),([],True)):
        q=go(dict(s,up=up,pose=pose),False); print('   up',up,'turned' if pose else 'upright',q[0],'' if q[0]=='OK' else re.sub(r'(refused )?at .*?: ','',str(q[1]))[:230],flush=True)
