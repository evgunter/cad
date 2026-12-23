import re,json,collections,sys
R=json.load(open('rows.json')); by={r[3]:r for r in R}
D=collections.defaultdict(list)
for p in ('gate4-default-pass.tsv','sa.jsonl.tsv','sd.jsonl.tsv','snf.jsonl.tsv','st.jsonl.tsv','gate4-1e-12-pass.tsv','gate4-1e-6-pass.tsv'):
    try: fh=open(p)
    except: continue
    for l in fh:
        b,t,T,n,c,x=l.rstrip('\n').split('\t'); k=f'{b} {t}'
        if k not in by or (D[k] and D[k][0][0]!=p): continue
        head,*ex=x.split(' @@ '); kinds=re.sub(r'\w+Key\(\w+\)=','',c); sh=re.search(r'shared: (\w+)',head); st=re.search(r'arm: (\w+)|stop: (\w+)|kind: (\w+)',head)
        root=[];deep=[]
        for e in ex:
            m=re.match(r'(\S+) FaceKey\((\w+)\):(\S+) FaceKey\((\w+)\):(\S+) n=(\d+) cell=\[(.*?)\]',e)
            if not m: continue
            w=[float(z) for z in m[7].split(',')]; q=max(w[i+1]-w[i] for i in (0,2,4,6)); s=f'({m[3]},{m[5]})'
            if m[1].startswith('stuck') or 'refuse' in m[1]: root.append('ROOT'+s)
            elif q<1e-3: deep.append('floor:'+('nosep' if m[1]=='no-separator' else s)+'x'+m[6])
        D[k].append((p,kinds,(st and next(z for z in st.groups() if z) or '?')+'/'+(sh[1] if sh else ''),' '.join(root+deep) or 'coarse only: '+' '.join(sorted({re.match(r'(\S+)',e)[1]+''.join(re.findall(r'\):(\S+)',e)[:2]) for e in ex}))[:120]))
if __name__=='__main__':
    for c in sys.argv[1:]:
        rs=[r for r in R if r[1]==c]; print('=====',c,len(rs),'traced',sum(r[3] in D and bool(D[r[3]]) for r in rs))
        for r in rs:
            v=list(dict.fromkeys(x[1:] for x in D.get(r[3],[])))
            print(r[3].split('::')[-1][:52],'|',r[4],'|',' || '.join(' '.join(x) for x in v[:3])[:330] or '-- untraced '+r[6])
