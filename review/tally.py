import sys,re,collections
def load(p, skip=()):
    rows=[]
    for l in open(p,errors='replace'):
        if not l.startswith('TMPGATE'): continue
        t=re.search(r'test=(\S+)',l).group(1)
        if t.split('::')[-1] in skip: continue
        v=re.search(r'verdict=(.*?) receipt=',l).group(1)
        if v=='Embedded': k='Embedded'
        elif v.startswith('Crosses'): k='Crosses'
        elif 'Budget' in v: k='Budget'
        elif 'shared: Vertex' in v: k='R:Vertex'
        elif 'shared: Edge' in v: k='R:Edge'
        else: k='other:'+v[:40]
        rows.append((t,re.search(r'solid=\S+ faces=\d+',l).group(0),k,v))
    return rows
skip=set(sys.argv[3].split(',')) if len(sys.argv)>3 else set()
a,b=load(sys.argv[1],skip),load(sys.argv[2],skip)
print(len(a),collections.Counter(r[2] for r in a))
print(len(b),collections.Counter(r[2] for r in b))
ca=sorted(r[3] for r in a if r[2]=='Crosses'); cb=sorted(r[3] for r in b if r[2]=='Crosses')
print('crosses identical:',ca==cb)
ka=collections.Counter((r[0],r[1],r[2]) for r in a); kb=collections.Counter((r[0],r[1],r[2]) for r in b)
print('moves:', ka-kb, kb-ka)
