import re,ast,math,collections,sys
sys.path.insert(0,'/tmp/claude-0/s/735700439799/scratchpad/py')
from shapely.geometry import Polygon,box
from shapely.ops import unary_union
S='/tmp/claude-0/s/735700439799/scratchpad/out/'
def ref(ws):
    xs=sorted({x for w in ws for x in w[4]}|{-1,5})
    vu=vi=vl=0; slab=box(-1,-0.5,5,1)
    for a,b in zip(xs,xs[1:]):
        m=(a+b)/2; T=[]
        for (A,B,q1,q2,(x0,x1)) in ws:
            if x0<m<x1:
                f=lambda d,l:(2+l*math.cos(math.radians(d)),1+l*math.sin(math.radians(d)))
                T.append(Polygon([(2,1),f(A,q1),f(B,q2)]))
        u=unary_union(T) if T else Polygon()
        inside=u.intersection(slab).area
        vl+=u.area*(b-a); vi+=inside*(b-a); vu+=(slab.area+u.area-inside)*(b-a)
    sl=54.0
    return vl,vi,vu
def cls(x):
    if 'LoopTurn' in x: return 'LoopTurn'
    if 'LineWedges' in x: return 'LineWedges'
    m=re.search(r'what: "([^"]+)"',x)
    if m: return m[1][:60]
    if 'Coincidence(Sectors' in x: return 'Sectors in band'
    m=re.search(r'ERR (\w+)',x); return m[1] if m else x[:50]
def load(f):
    base={};alt=collections.defaultdict(list);ws={};parts={}
    for l in open(S+f):
        if l.startswith('WS '):
            m=re.match(r'WS (\S*) \[.*?\] (\[.*\])$',l); ws[m[1]]=ast.literal_eval(m[2])
        elif l.startswith('PARTS'): _,t,n,o=l.split(); parts[t]=(n,o)
        elif l.startswith('ORDER'):
            m=re.match(r'ORDER (.*?) (Union|Intersect|Subtract) \[.*?\] of .* gives (.*)$',l); alt[(m[1],m[2])].append(m[3])
        else:
            m=re.match(r'(.*?) (Union|Intersect|Subtract) (.*)$',l)
            if m: base[(m[1],m[2])]=m[3]
    return base,alt,ws,parts
def vol(x):
    m=re.search(r'vol (.*)$',x)
    if not m: return None
    v=re.findall(r'-?\d+\.\d+(?:e-?\d+)?',m[1]); return float(v[0]) if v else None
no,yes=load('p_no.txt'),load('p_yes.txt')
c=collections.Counter()
for k,b in no[0].items():
    if not k[0].endswith(('ls','sl')) or not (k[0].startswith(('wlong','c1609','c623'))): continue
    y=yes[0].get(k,'ABSENT'); t=k[0][:-2]
    vl,vi,vu=ref(no[2][t]); want={'Union':vu,'Intersect':vi,'Subtract':(vl-vi) if k[0].endswith('ls') else 54-vi}[k[1]]
    def say(x):
        if x.startswith('BODY'):
            v=vol(x); return 'BODY ok' if v is not None and abs(v-want)<1e-6 else f'BODY v={v} want={want:.6f}'
        return cls(x)
    A,B=say(b),say(y); N=30 if k[0][0]=='c' else 12
    ya=collections.Counter(say(x) for x in yes[1].get(k,[]));
    c[(A,B)]+=1
    if A!='BODY ok' or B!='BODY ok' or ya: print(k[0],k[1],'parts',no[3].get(t),'|',A,'->',B,'| other orders after:',dict(ya))
print(); [print(n,a,'->',b) for (a,b),n in c.most_common()]
