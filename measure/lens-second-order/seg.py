import re,sys,collections
seg=[]; out=collections.OrderedDict()
for l in open(sys.argv[1]):
    if l.startswith('TMPLENS'): seg.append(l.split(' test=')[0][8:]); continue
    if l.startswith('TMPGATE'):
        m=re.search(r'a: FaceKey\((\w+)\), b: FaceKey\((\w+)\), shared: (\w+\(\w+\(\w+\)\))',l)
        if m:
            a,b,sh=m.groups()
            pair=[s for s in seg if (f'FaceKey({a}):' in s.split(' / ')[0] and f'FaceKey({b}):' in s.split(' / ')[1].split(' ')[0]) or (f'FaceKey({b}):' in s.split(' / ')[0] and f'FaceKey({a}):' in s.split(' / ')[1].split(' ')[0])]
            d=re.search(r'discharged: (\d+)',l).group(1)
            key=(a,b,sh,d)
            if key not in out:
                c=collections.Counter(pair)
                out[key]=(len(pair), c.most_common(int(sys.argv[2]) if len(sys.argv)>2 else 3))
        seg=[]
for k,(n,top) in out.items():
    print('==',k,'pair calls',n)
    for s,c in top: print('  ',c,s)
