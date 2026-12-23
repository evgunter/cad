import re,collections,json
C=collections.defaultdict(set)
def shape(l):
    t,s,o,f,v,oth,uses,ang,parts,h=l.rstrip('\n').split('\t'); P=parts.split(' , '); n=int(uses.split()[1]); S=[p for p in P if p[0]=='S']
    a=ang.split()[1]
    if n==2 and len(S)==1:
        if a!='-' and abs(float(a)-180)<1e-3 and s!='Torus' : k='A'
        elif s=='Torus' and any('Circle/iso' in p for p in P): k='B'
        else: k=f'other(1 of 2 shared, {s}, {a}, {parts})'
    elif n==4: k=f'four uses: {s} {parts}'
    else: k=f'other({n} uses, {len(S)} shared, {s}, {a}, {parts})'
    return t,k
for l in open('corners.tsv'):
    t,k=shape(l); C[t].add(k)
F=collections.defaultdict(collections.Counter)
for l in open('s9t.jsonl.tsv'):
    b,t,T,n,c,x=l.rstrip('\n').split('\t'); head,*ex=x.split(' @@ '); kinds=re.sub(r'\w+Key\(\w+\)=','',c); w=re.search(r'arm: (\w+)|stop: (\w+)|kind: (\w+)|why: (\w+)',head); sh=re.search(r'shared: (\w+)',head)
    root=[]; floor=[]
    for e in ex:
        m=re.match(r'(\S+) FaceKey\((\w+)\):(\S+) FaceKey\((\w+)\):(\S+) n=(\d+) cell=\[(.*?)\]',e)
        if not m: continue
        W=[float(z) for z in m[7].split(',')]; q=max(W[i+1]-W[i] for i in(0,2,4,6)); s=f'({m[3]},{m[5]})'
        if m[1].startswith('stuck'): root.append('root'+s)
        elif q<1e-3: floor.append(('nosep' if m[1]=='no-separator' else s)+'x'+m[6])
    F[t][f"{kinds} | {next(z for z in w.groups() if z) if w else '?'} {sh[1] if sh else ''} | {' '.join(root) or 'floor '+' '.join(floor)}"]+=1
if __name__=='__main__':
    st={json.loads(l)[0].split(' ')[1]:json.loads(l)[1:3] for l in open('s9t.jsonl')}
    for t in sorted(set(C)|set(F)|set(st)):
        print('##',t,st.get(t,'running'),sorted(k[:150] for k in C[t]))
        for k,n in F[t].most_common(8): print('    ',n,k[:220])
