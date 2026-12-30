import sys,re,glob,collections
exec(open('newt3.py').read().split("m,_=")[0])
tot=collections.Counter(); ex=[]
for x in sys.argv[1:]:
    try: m,_=load(f'r2-11300-main-{x}.log');h,p=load(f'r2-11300-{x}.log')
    except FileNotFoundError: continue
    for (i,k),s in h.items():
        q=re.fullmatch(r'\((\(.*\)|\w)([+.])(\w)\)',k)
        if not q: continue
        a,o,b=q.groups(); r=f'({b}{o}{a})'
        t=h.get((i,r))
        if t is None or (len(a)==1 and a>b): continue
        A,B=s.startswith('right'),t.startswith('right')
        if A!=B:
            ma,mb=[(m.get((i,z)) or '-').startswith('right') for z in (k,r)]
            tot['head one order; main '+('both' if ma and mb else 'one' if ma!=mb else 'neither')]+=1
            if ma==mb: ex.append((x,i,k,r,(t if A else s)[:150]))
        ma,mb=[(m.get((i,z)) or '-').startswith('right') for z in (k,r)]
        if ma!=mb: tot['main one order; head '+('both' if A and B else 'one' if A!=B else 'neither')]+=1
        tot['pairs']+=1
print(tot)
for e in ex: print(e)
