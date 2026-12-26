"""Re-reads WRONG lines of the block families where two planes 1 gap apart
print one label (x=4.00, y=4.00): those planes are left out."""
import re,sys,ast,collections
def lit(s): return ast.literal_eval(s)
def want(s):
    s=re.sub(r'Some\(\{',r'{',s).replace('})','}'); s=re.sub(r': None',': None',s)
    return lit(s)
for f in sys.argv[1:]:
    c={};out=collections.Counter()
    for l in open(f):
        m=re.match(r'(?:.*\.\.\. )?CASE (\S+) .*? want (.*)$',l)
        if m:
            try:c[m[1]]=want(m[2])
            except Exception as e: out['unparsed']+=1
            continue
        m=re.match(r'ORDER (\S+) (\[.*?\]) (\w+) ?(.*)$',l)
        if not m: continue
        v=m[3]
        if v=='WRONG':
            got=collections.defaultdict(dict)
            for k,s in lit(m[4]).items(): got[k.rsplit(':',1)[1]][k]=s
            w=c[m[1]]; skip={'x=4.00','y=4.00'}
            un={p for p in w if w[p] is None}
            bad=[p for p in set(w)|set(got) if p not in skip and p not in un and w.get(p,{})!=got.get(p,{}) and (p in w)]
            extra=[p for p in got if p not in w and p not in skip]
            v='wrong' if bad else ('right*' if not extra else 'right* +unscored')
            if bad: print('  ',m[1],m[2],bad)
        out[v]+=1
    print(f,dict(out))
