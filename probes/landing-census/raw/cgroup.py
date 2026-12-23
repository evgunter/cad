import json,re,sys,collections
main=json.load(open('main.json'))
def finds(p):
    G=collections.defaultdict(list)
    try: fh=open(p)
    except FileNotFoundError: return G
    for l in fh:
        b,t,T,n,c,x=l.rstrip('\n').split('\t'); head,*ex=x.split(' @@ ')
        k=re.sub(r'\w+Key\(\w+\)=','',c); sh=re.search(r'shared: (\w+)',head); a=re.search(r'arm: (\w+)|stop: (\w+)|kind: (\w+)|why: (\w+)|refusal: (\w+)',head)
        E=collections.Counter()
        for e in ex:
            m=re.match(r'(\S+) FaceKey\((\w+)\):(\S+) FaceKey\((\w+)\):(\S+) n=(\d+)',e)
            if m: E[f'{m[1]}({m[3]},{m[5]})']+=int(m[6])
        G[f'{b} {t}'].append((k,T[-3:],next((z for z in a.groups() if z),'') if a else head[:30],sh[1] if sh else '',E))
    return G
if __name__=='__main__':
    pre,skip=sys.argv[1],int(sys.argv[2]) if len(sys.argv)>2 else 0
    G=finds(pre+'.jsonl.tsv'); 
    for l in list(open(pre+'.jsonl'))[skip:]:
        t,s,q,m=json.loads(l); 
        if s=='PASS': continue
        k=t if ' ' in t else 'sweep::all '+t
        mm={r[:4]:v[0]+'%.0f'%v[1] for r,v in (main.get(k+'|default') or {}).items()}
        print(s,q,k.split(' ')[1],mm)
        f=G.get(k)
        if not f: print('      no finding;',re.sub(r'\s+',' ',m)[:260])
        else:
            for x in list(dict.fromkeys((a[0],a[1],a[2],a[3],' '.join(f'{e}×{n}' for e,n in a[4].most_common(4))) for a in f))[:2]: print('     ',*x)
