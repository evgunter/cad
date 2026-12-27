import subprocess,re,math,os
import sys
for f,s in [(sys.argv[1],int(sys.argv[2]))]:
    e=subprocess.run(['bin/ring.head',f,str(s),str(s+1)],env=dict(os.environ,REVIEW_SHOW='1'),capture_output=True,text=True).stderr
    P=[l for l in e.split('\n') if l.startswith('PRISM')]
    def pts(l):
        a,z=re.match(r'PRISM (\[.*\]) z (.*)',l).groups(); a=eval(a); return [(p[0],p[1]) if isinstance(p[0],tuple) else (p,0.0) for p in a],eval(z)
    sq=next(pts(l)[0] for l in P if '), -0' not in l and '), 0' not in l)
    ang=math.atan2(sq[1][0][1]-sq[0][0][1],sq[1][0][0]-sq[0][0][0])
    c,n=math.cos(ang),math.sin(ang); print('==',f,s,'turn',round(ang,9))
    for l in P:
        q,z=pts(l); print('  ',[((round(c*x+n*y,9)+0.0,round(-n*x+c*y,9)+0.0),b) for (x,y),b in q],z)
