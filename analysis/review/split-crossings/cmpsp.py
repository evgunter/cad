import json,sys,collections,re
P=__import__('os').environ['OUT']+'/'; H=json.load(open(P+'n_sp.json')); 
try: B=json.load(open(P+'m_sp.json'))
except FileNotFoundError: B={}
C=collections.Counter(); why=collections.Counter(); show=collections.defaultdict(list)
swap=lambda s:re.sub('"Above"|"Below"|Above|Below',lambda m:{'A':'B','B':'A'}[m[0].strip('"')[0]].join(['"','"']) .replace('A','Above').replace('B','Below') if m[0][0]=='"' else ('Below' if m[0]=='Above' else 'Above'),s)
def norm(h,sw=False): 
    if h is None: return None
    return sorted([[a,swap(b) if sw else b,t,p] for a,b,t,p in h['n']],key=str),h['c']
def flip(name):
    d=json.loads(name)
    return d
def cross(h):   # crossing vertices at their positions
    o=collections.Counter()
    for a,b,t,p in (h['n'] if h else []):
        if a!='V' or t!='u': continue
        d=json.loads(b); s=d['path'][0]
        if 'CrossingVertex' in s and len(d['path'])==1:
            c=s['CrossingVertex']; e=c['edge']; q=c['sense']
            if isinstance(q,dict) and 'Through' in q:
                en=q['Through']['entering']; seam=[x['Seam'] for x in e['path'] if 'Seam' in x]
                q=('ent',json.dumps(en))+((json.dumps([seam[0]['b' if en==[seam[0]['a']] else 'a']]),) if seam and len(en)==1 else ('?',))
            o[(json.dumps(e),q if isinstance(q,tuple) else str(q),tuple(p))]+=1
    return o
def mate(q): return {'Enters':'Leaves','Leaves':'Enters','Inside':'Outside','Outside':'Inside'}[q]
def agree(x,y):
    x,y=list(x.elements()),list(y.elements())
    if len(x)!=len(y): return False
    if all(isinstance(q,str) for q in x+y): return collections.Counter(map(mate,x))==collections.Counter(y)
    return len(x)==1 and isinstance(x[0],tuple) and isinstance(y[0],tuple) and x[0][1]!=y[0][1]
for k,h in H.items():
    b=B.get(k); 
    if 'ERR' in h: C['crash/timeout head']+=1; show['err'].append((k,h['ERR'][:150])); continue
    if '+' not in h:   # the th_ scenes: plain sig
        if b is None: continue
        C['reader same' if (h.get('fev'),h.get('nh'),h.get('ERR'))==(b.get('fev'),b.get('nh'),b.get('ERR')) else 'READER DIFFERS']+=1; continue
    for s in '+-':
        x=h[s]; y=b.get(s) if b else None
        if b and 'ERR' in b: C['main timeout']+=1
        if isinstance(x,str): C['head refuses']+=1; why[re.sub(r'[0-9a-f]{12}|\d+v\d+|-?\d[\d.e-]*','#',x)[-170:]]+=1
        else:
            C['head builds']+=1
            for i in (0,1):
                if x[i] and x[i]['ok'] is not True: C['INVALID']+=1; show['invalid'].append((k,s,x[i]['ok']))
            # complementary crossings
            a,c=cross(x[0]),cross(x[1])
            C['crossings read']+=sum(a.values())+sum(c.values())
            pa={(e,p):collections.Counter() for e,q,p in a}|{}
            for (e,q,p),n in a.items(): pa[e,p][q]+=n
            pc=collections.defaultdict(collections.Counter)
            for (e,q,p),n in c.items(): pc[e,p][q]+=n
            for key in pa.keys()&pc.keys():
                if not agree(pa[key],pc[key]):
                    qs=[sorted(map(str,z)) for z in(pa[key],pc[key])]
                    cusp=any(set(z)=={'Enters','Leaves'} for z in qs) or any(len(z)==2 for z in qs)
                    C['cusps beside a touch' if cusp else 'HALVES DISAGREE']+=1
                    if not cusp: show['disagree'].append((k,s,qs,key[1]))
                else: C['halves agree']+=1
        if y is not None:
            t=('built' if not isinstance(y,str) else 'refused')+' on main, '+('built' if not isinstance(x,str) else 'refused')+' here'; C[t]+=1
            if t.startswith('built') and t.endswith('built here'):
                same=[norm(z) for z in x]==[norm(z) for z in y]; C['same names' if same else 'NAMES DIFFER']+=1
                if not same: show['differ'].append((k,s,[(u,v) for u,v in zip(x,y) if norm(u)!=norm(v)] and 'x'))
            if t=='built on main, refused here': show['LOST'].append((k,s,x[-200:]))
            if t.startswith('refused') and 'built here' in t: show['cured'].append(k)
    if not any(isinstance(h[s],str) for s in '+-'):
        p,q=h['+'],h['-']; ok=norm(p[0])==norm(q[1],True) and norm(p[1])==norm(q[0],True); C['reversed plane agrees' if ok else 'REVERSED DIFFERS']+=1
        if not ok: show['reversed'].append(k)
    elif isinstance(h['+'],str)!=isinstance(h['-'],str): C['ONE WAY REFUSES']+=1; show['oneway'].append((k,[z[-200:] for z in h.values() if isinstance(z,str)]))
for a,b in sorted(C.items()): print(b,a)
for a,b in why.most_common(9): print('  ',b,a)
for a,b in show.items(): print('##',a,len(b),b[:14])
