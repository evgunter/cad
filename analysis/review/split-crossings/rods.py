from lib import *
import sys,re,time,math
import concurrent.futures as cf
def rod(d,r,lo,hi,axis,at,roll):   # a round rod along z or y; its two walls part at `roll` about its axis
    a=math.radians(roll); s,c=(round(math.sin(a),15)+0.,round(math.cos(a),15)+0.)
    f=axes_at((at[0],at[1],lo),(c,s,0),(-s,c,0)) if axis=='z' else axes_at((at[0],lo,at[1]),(s,0,c),(c,0,-s))
    return cyl(d,r,hi-lo,f)
def one(spec):
    op,r1,r2,rl1,rl2,off,z,b1,b2=spec
    d=Doc(); A=rod(d,r1,b1[0],b1[1],'z',(0,0),rl1); B=rod(d,r2,b2[0],b2[1],'y',(off,z),rl2)
    n={'A+B':lambda:U(d,A,B),'B+A':lambda:U(d,B,A),'A-B':lambda:S(d,A,B),'B-A':lambda:S(d,B,A),'A*B':lambda:X(d,A,B),'B*A':lambda:X(d,B,A)}[op]()
    if os.environ.get('EPS'): d.apply(DocEdit.set_tolerance(float(os.environ['EPS'])))
    ev=evaluate(d)
    if ev.succeeded(n):
        b=ev.value(n).body(); q=b.mass_properties(Settle.resolution(1e-5*m).within(65536.)).met(); return 'ok %.6f'%float(repr(q.volume).split()[0] if ' ' in repr(q.volume) else repr(q.volume))
    try: ev.value(n)
    except Exception as e:
        t=re.sub(r'\s+',' ',str(e)); return 'REFUSES '+t[t.find('refused:')+8:][:330]
D0=('A+B',.6,.4,0,0,0.,1.,(-1,3),(-3,3))
def v(**k):
    n=['op','r1','r2','rl1','rl2','off','z','b1','b2']; return tuple(k.get(x,y) for x,y in zip(n,D0))
if __name__=='__main__':
    T=eval(sys.argv[1])
    with cf.ProcessPoolExecutor(int(os.environ.get('J','3'))) as ex:
        for k,r in zip(T,ex.map(one,T)): print(k,r,flush=True)
