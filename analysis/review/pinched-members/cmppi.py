import json,collections,re,sys
M=sys.argv[1] if len(sys.argv)>1 else 'pi'
P=__import__('os').environ.get('OUT','/home/user/p'); H=json.load(open(P+'/n_'+M+'.json'))
try: B=json.load(open(P+'/m_'+M+'.json'))
except FileNotFoundError: B={}
C=collections.Counter(); S=collections.defaultdict(list); W=collections.Counter()
def near(a,b): return len(a)==len(b) and all(x==y or (x!='tie' and y!='tie' and len(x)==len(y) and all(abs(s-t)<.035 for s,t in zip(x,y))) for x,y in zip(a,b))
def same(a,b): return set(a)==set(b) and all(near(a[k],b[k]) for k in a)
cat=lambda e:'timeout' if e=='TIMEOUT' else 'the old bug' if 'recorded discard' in e else 'PINCH_UNSAID' if 'pinched at a point' in e else 'naming' if 'emission' in e else 'crash' if 'CRASH' in e else 'kernel'
g=collections.defaultdict(list)
for k,h in H.items():
    b=B.get(k); g[k[3:].split('@')[0]].append(k)
    if 'ERR' in h:
        C['here: '+cat(h['ERR'])]+=1; W[cat(h['ERR']),re.sub(r'[0-9a-f]{12}|\d+v\d+|-?\d[\d.e-]*','#',h['ERR'])[-140:]]+=1
        if cat(h['ERR']) not in('kernel','timeout'): S[cat(h['ERR'])].append(k)
    else:
        C['here: builds']+=1
        if h['ok'] is not True or not h['wt']: S['INVALID'].append((k,h['ok'],h['wt']))
    if b:
        t=('builds' if 'ERR' not in b else cat(b['ERR']))+' -> '+('builds' if 'ERR' not in h else cat(h['ERR'])); C['main '+t]+=1
        if 'ERR' not in b and 'ERR' in h: S['LOST'].append((k,h['ERR'][-150:]))
        if 'ERR' not in b and 'ERR' not in h:
            C['same names and places' if same(b['n'],h['n']) else 'NAMES DIFFER']+=1
            if not same(b['n'],h['n']): S['differ'].append((k,b['ties'],h['ties'],len(set(b['n'])^set(h['n']))))
            if sum(h['ties'])>sum(b['ties']): S['MORE TIES'].append(k)
for w,D in(('here',H),('main',B)):
    n=0
    for q,ks in g.items():
        r=[D[k] for k in ks if k in D]; ok=[x for x in r if 'ERR' not in x]
        if len(ok)>1 and not all(same(ok[0]['n'],x['n']) for x in ok[1:]): n+=1; S['names by order, '+w].append(q)
        if 0<len(ok)<len(r): S['builds in some orders, '+w].append(q)
    C['scenes whose names turn on order, '+w]=n
print(len(g),'scenes'); [print(b,a) for a,b in sorted(C.items())]; [print('  ',b,a) for a,b in W.most_common(8)]; [print('##',a,len(b),b[:12]) for a,b in S.items()]
