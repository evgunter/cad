# Does OCC misread the whole ELLIPSE exactly where 1e3*c == 1e3*a? FX=fixtures freecadcmd review/sliver.py
import math,os,random,Part,tempfile
t=open(os.environ["FX"]+"/spheroid.step").read(); random.seed(7); f=tempfile.mktemp(suffix=".step")
def ok(a,c):
    x=t.replace("ELLIPSE('', #17, 2.0, 1.0)","ELLIPSE('', #17, %r, %r)"%(c,a)).replace("(0.0, 2.0, 0.0)","(0.0, %r, 0.0)"%c).replace("(0.0, -2.0, 0.0)","(0.0, %r, 0.0)"%-c).replace("ELLIPSE('', #4, 1.0, 2.0)","ELLIPSE('', #4, %r, %r)"%(a,c))
    open(f,"w").write(x); s=Part.Shape(); s.read(f)
    return s.isValid() and abs(s.Volume/(4e9/3*math.pi*a*a*c)-1)<1e-9
n=dict(agree=0,equal_mm=0,disagree=0); bad=[]
for i in range(900):
    a=10**random.uniform(-3,2.5); c=a
    for _ in range(random.choice([1,1,1,2,3,1000])): c=math.nextafter(c,math.inf)
    rule=1e3*c>1e3*a; r=ok(a,c); n["equal_mm"]+=not rule
    if r==rule: n["agree"]+=1
    else: n["disagree"]+=1; bad.append((a,c,rule,r))
print(n,bad[:5])
for name,k in (("m",1.0),("cm",1e2),("inch",1/0.0254),("inch via mm",1e3/25.4),("um",1e6)):
    m=0;N=300000
    for i in range(N):
        a=10**random.uniform(-3,2.5); c=math.nextafter(a,math.inf); m+= (1e3*c>1e3*a) and not (k*c>k*a)
    print(name,"neighbour pairs the writer calls longer and that unit calls equal: %.1f%%"%(100*m/N))
os.unlink(f)
