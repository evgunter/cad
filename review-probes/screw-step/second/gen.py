import math,sys,os
T=2*math.pi
class S:
    def __init__(s): s.l=[];s.n=100
    def a(s,t): s.n+=1; s.l.append('#%d=%s;'%(s.n,t)); return '#%d'%s.n
    def p(s,x,y,z): return s.a("CARTESIAN_POINT('',(%r,%r,%r))"%(float(x),float(y),float(z)))
    def d(s,x,y,z): return s.a("DIRECTION('',(%r,%r,%r))"%(float(x),float(y),float(z)))
    def ax(s,o,z,x): return s.a("AXIS2_PLACEMENT_3D('',%s,%s,%s)"%(s.p(*o),s.d(*z),s.d(*x)))
    def v(s,p): return s.a("VERTEX_POINT('',%s)"%s.p(*p))
def arc(a0,sw,q):
    h=sw/q/2; return [((math.cos(a0+h*i)/(math.cos(h) if i%2 else 1),math.sin(a0+h*i)/(math.cos(h) if i%2 else 1)),math.cos(h) if i%2 else 1.) for i in range(2*q+1)]
def kn(q): return ','.join('3' if i in(0,q) else '2' for i in range(q+1)),','.join('%d.'%i for i in range(q+1))
def curve(s,a0,sw,z,climb=0.,R=1.):
    q=max(1,math.ceil(abs(sw)/(math.pi/2)-1e-9)); A=arc(a0,sw,q); n=len(A)
    ps=[s.p(R*x,R*y,z+climb*i/(n-1)) for i,((x,y),w) in enumerate(A)]; m,k=kn(q)
    return s.a("(BOUNDED_CURVE()B_SPLINE_CURVE(2,(%s),.UNSPECIFIED.,.F.,.F.)B_SPLINE_CURVE_WITH_KNOTS((%s),(%s),.UNSPECIFIED.)CURVE()GEOMETRIC_REPRESENTATION_ITEM()RATIONAL_B_SPLINE_CURVE((%s))REPRESENTATION_ITEM(''))"%(','.join(ps),m,k,','.join(repr(w) for _,w in A)))
def band(s,a0,sw,R=1.,R1=None,z0=-.5,z1=1.5):
    if sw is None: return s.a("CYLINDRICAL_SURFACE('',%s,%r)"%(s.ax((0,0,0),(0,0,1),(1,0,0)),R))
    q=max(1,math.ceil(sw/(math.pi/2)-1e-9)); A=arc(a0,sw,q); R1=R1 or R
    rows=[];ws=[]
    for (x,y),w in A: rows.append('(%s,%s)'%(s.p(R*x,R*y,z0),s.p(R1*x,R1*y,z1))); ws.append('(%r,%r)'%(w,w))
    m,k=kn(q)
    return s.a("(BOUNDED_SURFACE()B_SPLINE_SURFACE(2,1,(%s),.UNSPECIFIED.,.F.,.F.,.F.)B_SPLINE_SURFACE_WITH_KNOTS((%s),(2,2),(%s),(0.,1.),.UNSPECIFIED.)GEOMETRIC_REPRESENTATION_ITEM()RATIONAL_B_SPLINE_SURFACE((%s))REPRESENTATION_ITEM('')SURFACE())"%(','.join(rows),m,k,','.join(ws)))
def line(s,p,q):
    d=[b-a for a,b in zip(p,q)];L=math.dist(p,q); return s.a("LINE('',%s,%s)"%(s.p(*p),s.a("VECTOR('',%s,1.)"%s.d(*[x/L for x in d]))))
def edge(s,a,b,c,t=True): return s.a("EDGE_CURVE('',%s,%s,%s,.%s.)"%(a,b,c,'T' if t else 'F'))
def face(s,uses,surf,sense=True,more=()):
    B=[]
    for i,u in enumerate([uses,*more]):
        L=s.a("EDGE_LOOP('',(%s))"%','.join(s.a("ORIENTED_EDGE('',*,*,%s,.%s.)"%(e,'T' if f else 'F')) for e,f in u))
        B.append(s.a("%s('',%s,.T.)"%('FACE_OUTER_BOUND' if i==0 else 'FACE_BOUND',L)))
    return s.a("ADVANCED_FACE('',(%s),%s,.%s.)"%(','.join(B),surf,'T' if sense else 'F'))
def finish(s,faces,name):
    b=s.a("MANIFOLD_SOLID_BREP('',%s)"%s.a("CLOSED_SHELL('',(%s))"%','.join(faces)))
    t=open('steps/rod1rh.step').read(); pre=t.split('DATA;\n')[0]
    tail=[l for l in t.split('DATA;\n')[1].split('ENDSEC;')[0].splitlines()]
    i=[k for k,l in enumerate(tail) if 'MANIFOLD_SOLID_BREP' in l][0]; import re
    old=tail[i].split(' ')[0]; tail=tail[i+1:]
    tail=[re.sub(r'#(\d+)',lambda m: b if '#'+m[1]==old else '#%d'%(int(m[1])+5000000),l) for l in tail]
    os.makedirs('gen',exist_ok=True)
    open('gen/%s.step'%name,'w').write(pre+'DATA;\n'+'\n'.join(s.l)+'\n'+'\n'.join(tail)+'\nENDSEC;\nEND-ISO-10303-21;\n')
def rim(s,A,B,a0,th,z,mode):
    """edge from A (angle a0) to B (a0+th); returns (edge, forward)"""
    if mode=='circle': return edge(s,A,B,s.a("CIRCLE('',%s,1.)"%s.ax((0,0,z),(0,0,1),(1,0,0)))),True
    if mode=='circleF': return edge(s,A,B,s.a("CIRCLE('',%s,1.)"%s.ax((0,0,z),(0,0,-1),(1,0,0))),False),True
    if mode=='spl': return edge(s,A,B,curve(s,a0,th,z)),True
    if mode=='splF': return edge(s,A,B,curve(s,a0+th,-th,z),False),True
    if mode=='splB': return edge(s,B,A,curve(s,a0+th,-th,z)),False
    if mode=='splBF': return edge(s,B,A,curve(s,a0,th,z),False),False
    if mode.startswith('long'): # a spline running past the edge: extra before, after (quarters)
        _,x,y,f=mode.split('_'); x=float(x);y=float(y)
        if f=='T': return edge(s,A,B,curve(s,a0-x,th+x+y,z)),True
        return edge(s,A,B,curve(s,a0+th+y,-(th+x+y),z),False),True
def pie(name,th,a0,mode,wall):
    s=S();P=lambda a,z:(math.cos(a),math.sin(a),z)
    b0=a0+th; C=[(0,0,0.),(0,0,1.)];A=[P(a0,0.),P(a0,1.)];B=[P(b0,0.),P(b0,1.)]
    c,a,b=[[s.v(p) for p in Q] for Q in (C,A,B)]
    ea=[edge(s,c[i],a[i],line(s,C[i],A[i])) for i in(0,1)];eb=[edge(s,c[i],b[i],line(s,C[i],B[i])) for i in(0,1)]
    vc,va,vb=[edge(s,q[0],q[1],line(s,Q[0],Q[1])) for q,Q in((c,C),(a,A),(b,B))]
    r=[rim(s,a[i],b[i],a0,th,float(i),mode) for i in(0,1)]
    f=lambda u,k:(u[0],u[1]==k)
    pl=lambda o,n,x: s.a("PLANE('',%s)"%s.ax(o,n,x))
    ca,sa,cb,sb=math.cos(a0),math.sin(a0),math.cos(b0),math.sin(b0)
    F=[face(s,[(eb[0],1),f(r[0],False),(ea[0],0)],pl(C[0],(0,0,-1),(1,0,0))),
       face(s,[(ea[1],1),f(r[1],True),(eb[1],0)],pl(C[1],(0,0,1),(1,0,0))),
       face(s,[(ea[0],1),(va,1),(ea[1],0),(vc,0)],pl(C[0],(sa,-ca,0),(0,0,1))),
       face(s,[(vc,1),(eb[1],1),(vb,0),(eb[0],0)],pl(C[0],(-sb,cb,0),(0,0,1))),
       face(s,[f(r[0],True),(vb,1),f(r[1],False),(va,0)],band(s,*wall))]
    finish(s,F,name)
def full(name,mode,wall,turns=1.):
    s=S(); A=[(1.,0,0.),(1.,0,1.)];a=[s.v(p) for p in A]
    va=edge(s,a[0],a[1],line(s,A[0],A[1]))
    if mode=='circle': r=[rim(s,a[i],a[i],0,T,float(i),'circle') for i in(0,1)]
    else: r=[rim(s,a[i],a[i],0,turns*T,float(i),mode) for i in(0,1)]
    f=lambda u,k:(u[0],u[1]==k)
    pl=lambda o,n: s.a("PLANE('',%s)"%s.ax(o,n,(1,0,0)))
    F=[face(s,[f(r[0],False)],pl((0,0,0),(0,0,-1))),face(s,[f(r[1],True)],pl((0,0,1),(0,0,1))),
       face(s,[f(r[0],True),(va,1),f(r[1],False),(va,0)],band(s,*wall))]
    finish(s,F,name)
if __name__=='__main__':
    import itertools
    n=0
    ths=[0.3,math.pi-1e-3,math.pi,math.pi+1e-3,math.pi+.1,4.5,6.0,T-1e-3]
    modes=['circle','circleF','spl','splF','splB','splBF','long_0.5_0.7_T','long_0.5_0.7_F','long_3_4_T','long_3_4_F','long_0_6.5_T']
    walls={'cyl':lambda a:(0,None),'w5':lambda a:(a-.3,2.5*math.pi),'w8':lambda a:(a-2.,2*T),'w4s':lambda a:(a+.15,T)}
    for t,m,(w,g) in itertools.product(ths,modes,walls.items()):
        pie('pie_%.4f_%s_%s'%(t,m,w),t,0.7,m,g(.7)); n+=1
    for m in('circle','spl','splF','splB'):
        for w,g in walls.items():
            for tu in ((1.,) if m=='circle' else (1.,2.,1.25)): full('full_%s_%g_%s'%(m,tu,w),m,g(0.),tu); n+=1
    print(n)
