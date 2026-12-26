"""run.py <seed> <n> <jobs> <out>: random scenes; each with its feature and without, judged by orc.py"""
import sys,os,time,collections,re
sys.path[:0]=[os.path.dirname(os.path.abspath(__file__)),os.path.join(os.path.dirname(os.path.abspath(__file__)),'../bore-rim-split')]
from sp import *
from gen import *
from genb import sceneb,hair,tanr,jog
def prof(doc,V):
    p=Open.at((L(V[0][0]),L(V[0][1]))); n=len(V)
    for i in range(n):
        q=V[(i+1)%n]; T=Start if i==n-1 else (L(q[0]),L(q[1])); b=V[i][2]
        p=(p.tangent().line_to(T) if b==0 else p.tangent().arc_to(End(T))) if len(V[i])>3 else p.line_to(T) if b==0 else p.arc_to(Bulge(T,b))
    return doc.insert(Node.profile(p))
def build(s,feat=True):
    H=1.0; r=s['r']; doc=Doc(); pose=s.get('pose')
    if s.get('pocket'):
        host=poly(doc,[(-4,-4),(4,-4),(4,4),(-4,4)],3); tool=doc.insert(Node.extrude(prof(doc,s['V']),L(3))); b=sub(doc,host,at(doc,tool,host,z=1.0)); z=1.0; end='"Start"'
    else: tool=b=doc.insert(Node.extrude(prof(doc,s['V']),L(H))); z=H; end='"End"'
    t0=str(tool)
    for s in ([s]+s.get('more',[]) if feat else []):
        f=s['foot']; k=s['kind']
        if k=='through': b=sub(doc,b,at(doc,poly(doc,f,4),b,z=-2))
        elif k in('leanhole','leanpost'):
            fr=placing.axes_at(s['fr'][0],s['fr'][1],s['fr'][2]); g=s['w']/2; c=doc.insert(Node.extrude(doc.insert(Node.polygon([(Formula.length_in(x,m),Formula.length_in(y,m)) for x,y in((-g,-g),(g,-g),(g,g),(-g,g))])),L(6 if k=='leanhole' else 1.2)))
            t_=doc.place(c,doc.space(b),Placed.unmated(placing.moves(doc,fr))); b=sub(doc,b,t_) if k=='leanhole' else doc.insert(Node.union([b,t_]))
        elif k=='post': b=doc.insert(Node.union([b,at(doc,poly(doc,f,1.0+.5),b,z=z-.5)]))
        elif k=='blind': b=sub(doc,b,at(doc,poly(doc,f,2-s['t1']),b,z=H-2))
        else: b=sub(doc,b,at(doc,poly(doc,f,s['t2']-s['t1']),b,z=H-s['t2']))
    if pose:
        b=doc.place(b,doc.world,Placed.unmated(placing.moves(doc,placing.axes_at(*pose))))
    ev=evaluate(doc); B=ev.value(b).body(); B.validate()
    E=[e for e in ev.all_edges(b) if re.search(r'"node": ?"%s[^"]*","path": ?\[\{"RimEdge": ?\[%s'%(re.escape(ID(tool)),end),e if isinstance(e,str) else json.dumps(e))]
    return doc,b,ev,B,E,z
def ID(n): return re.search(r'([0-9a-f]{12})',repr(n))[1] if False else NODEID(n)
def NODEID(n):
    m_=re.search(r'\d*:?([0-9a-f]{8,16})',str(n)); return m_[0] if m_ else str(n)
def lean(s,R):
    """turns a scene's feature into a square prism that leans: through the plate, or standing in its top"""
    c=sum(complex(*p) for p in s['foot'])/4; w=min(max(abs(complex(*s['foot'][0])-c)*math.sqrt(2),.004),.25); tl=R.uniform(.1,.9); az=R.uniform(0,2*math.pi)
    W=(math.sin(tl)*math.cos(az),math.sin(tl)*math.sin(az),math.cos(tl)); a=(-math.sin(az),math.cos(az),0); b=(W[1]*a[2]-W[2]*a[1],W[2]*a[0]-W[0]*a[2],W[0]*a[1]-W[1]*a[0])
    s['kind']=R.choice(['leanhole','leanhole','leanpost']); s['pocket']=False; s['w']=w; s['tl']=tl; q=3 if s['kind']=='leanhole' else .6
    o=(c.real-q*W[0],c.imag-q*W[1],1-q*W[2]); s['fr']=(o,a,b); s['W']=W; s['ab']=(a,b); s['c']=c; s['t1']=0.0
def section(s,t):
    a,b=s['ab']; W=s['W']; g=s['w']/2; out=[]
    for x,y in((-g,-g),(g,-g),(g,g),(-g,g)):
        p=[s['c'].real+x*a[0]+y*b[0],s['c'].imag+x*a[1]+y*b[1],x*a[2]+y*b[2]]; k=(-t-p[2])/W[2]; out.append((p[0]+k*W[0],p[1]+k*W[1]))
    return out
def judge(s):
    J=[judge1(dict(s,more=[])) ]+[judge1(dict(q,V=s['V'],r=s['r'],verb=s['verb'])) for q in s.get('more',[])]
    for w in('crosses','near','swallowed','clear'):
        k=[j for j in J if j[0]==w]
        if k: return min(k,key=lambda j:j[1])
def judge1(s):
    S,ch=chain(s['V'],s['r']); r=s['r']; k=s['kind']
    if k[:4]=='lean':
        T=[0.0] if k=='leanpost' else [r*i/24 for i in range(25)]
        lo=min(margin(s['V'],S,ch,section(s,t),t,r,s['verb'])[0] for t in T)
        return ('clear' if lo>.002 else 'crosses' if lo<-.002 else 'near'),lo
    lo,hi=margin(s['V'],S,ch,s['foot'],s['t1'],r,s['verb'])
    if k=='void':
        lo2,hi2=margin(s['V'],S,ch,s['foot'],s['t2'],r,s['verb'])
        if hi2<-.002: return 'swallowed',hi2
    if lo>.002: return 'clear',lo
    if lo<-.002: return 'crosses',lo
    return 'near',lo
def blend(s,feat):
    doc,b,ev,B,E,z=build(s,feat)
    if len(E)!=len(s['V']) : return 'EDGES%d/%d'%(len(E),len(s['V'])),None,None
    if s.get('mask'):
        E=sorted(E,key=lambda e:int(re.search(r'"step": ?"(\d+)',e if isinstance(e,str) else json.dumps(e))[1])); E=[e for e,m_ in zip(E,s['mask']) if m_]
    v0=vol(B); n=doc.insert((Node.fillet if s['verb']=='fillet' else Node.chamfer)(b,L(s['r']),E)); ev=evaluate(doc)
    try: O=ev.value(n).body()
    except Exception as e: return 'REF',re.sub(r'^\w+ \w+ failed: ','',str(e)),None
    try: O.validate(); O.validate_geometric(); O.validate_pseudomanifold()
    except Exception as e: return 'INVALID',str(e)[:260],None
    try: q=meshcheck(O,.02,''); q='ok' if q!='OPEN' and not any(q[1:]) else str(q)
    except Exception as e: q='NOMESH '+str(e)[:100]
    return 'OK',vol(O)-v0,q
def job(sd):
    import orc; orc.MASK[0]=None
    R=random.Random(sd); s=(jog if os.environ.get('JOG') else tanr if os.environ.get('TAN') else hair if os.environ.get('HAIR') else sceneb if os.environ.get('FAR') else scene)(R); s['seed']=sd
    s['t2']=s['t1']+(.003 if os.environ.get('JOG') else R.uniform(.05,.9)*s['r']) if s['kind']=='void' else None
    if os.environ.get('TURN'):
        g=lambda:tuple(R.gauss(0,1) for _ in range(3)); s['pose']=((R.uniform(-9,9),R.uniform(-9,9),R.uniform(-9,9)),g(),g())
    if os.environ.get('PAIR'):
        S,ch=chain(s['V'],s['r']); P=complex(*s['V'][s['corner']][:2]); r=s['r']; s['pocket']=False
        if s['kind']!='post': s['t1']=max(s['t1'],.02*r); s['kind']='void'; s['t2']=s['t1']+R.uniform(.05,.6)*r
        c0=sum(complex(*p) for p in s['foot'])/4; w0=abs(complex(*s['foot'][0])-c0)
        for _ in range(80):
            c=P+cmath.rect(r*R.uniform(.05,2.4),R.uniform(0,2*math.pi)); w=R.choice([.02,.2])*r*R.uniform(.7,1.3); a=R.uniform(0,1.5)
            f=[(round((c+cmath.rect(w/math.sqrt(2),a+math.pi/2*j)).real,6),round((c+cmath.rect(w/math.sqrt(2),a+math.pi/2*j)).imag,6)) for j in range(4)]
            if min(ch[0].dist(complex(*p)) for p in f)<.004 or abs(c-c0)<w+w0+.01: continue
            q=dict(foot=f,kind='void' if s['kind']=='post' else 'post',t1=0.0,t2=None)
            if q['kind']=='void': q['t1']=R.uniform(.02,.97)*r; q['t2']=q['t1']+R.uniform(.05,.6)*r
            else: pass
            s['more']=[q]; break
        else: return s,'?',0,'NOPAIR',0.0
    if os.environ.get('PART'):
        for _ in range(4000):
            n=len(s['V'])
            if n>=4:
                k0=R.randrange(2,n); a0=R.randrange(n); W=[v[2] for v in s['V']]; e=(a0+k0-1)%n
                if not(W[a0-1] or W[a0] or W[e] or W[(e+1)%n]) : break
            s=(sceneb if os.environ.get('FAR') else scene)(R); s['seed']=sd; s['t2']=s['t1']+(.003 if os.environ.get('JOG') else R.uniform(.05,.9)*s['r']) if s['kind']=='void' else None
        s['mask']=[(i-a0)%n<k0 for i in range(n)]; s['pocket']=False
        if s['kind'] in('through','post'): s['kind']='blind'; s['t1']=R.uniform(.02,.97)*s['r']
        import orc
        orc.MASK[0]=s['mask']
        try: chain(s['V'],s['r'])
        except (ValueError,ZeroDivisionError): orc.MASK[0]=None; return s,'?',0,'NOCHAIN',0.0
    if os.environ.get('LEAN'):
        for _ in range(60):
            q=dict(s); lean(q,R); S,ch=chain(q['V'],q['r'])
            ts=[0.0,1.0] if q['kind']=='leanhole' else [0.0,.25,.6]     # stays inside the walls
            if all(min(ch[0].dist(complex(*p)) for p in section(q,t))>.004 for t in ts): s=q; break
        else: return s,'?',0,'NOLEAN',0.0
    try:
        S,ch=chain(s['V'],s['r']); T=taken(s['V'],S,ch,s['r'],s['verb'])*(1 if s['pocket'] else -1)
        j,mg=judge(s); base=blend(s,False)
        if base[0]!='OK': return s,j,mg,'BASE '+str(base[:2])[:260],T
        if abs(base[1]-T)>1e-6: return s,j,mg,'BASEVOL %.8f %.8f'%(base[1],T),T
        if base[2]!='ok': return s,j,mg,'BASEMESH '+base[2],T
        w=blend(s,True)
        if w[0]!='OK': return s,j,mg,w[0]+' '+str(w[1])[:330],T
        return s,j,mg,('OK' if abs(w[1]-T)<1e-6 else 'VOL %.8f %.8f'%(w[1],T))+('' if w[2]=='ok' else ' MESH '+w[2]),T
    except Exception as e: return s,'?',0,'EXC '+type(e).__name__+' '+str(e)[:260],0
if __name__=='__main__':
    from concurrent.futures import ProcessPoolExecutor as X
    a,n,j=map(int,sys.argv[1:4]); 
    with X(j) as x, open(sys.argv[4],'w') as f:
        for q in x.map(job,range(a,a+n)): f.write(repr(q)+'\n'); f.flush()
