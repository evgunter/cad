import sys,collections
for i in range(int(sys.argv[1]),int(sys.argv[2])):
    h=open(f'dump_{i}_new','rb').read(); b=open(f'dump_{i}_base','rb').read()
    c=collections.Counter(); ex=collections.defaultdict(list)
    for k,(x,y) in enumerate(zip(b,h)):
        if x!=y:
            key=chr(x)+'>'+chr(y); c[key]+=1
            ex[key].append(k)
    print(i,len(h),len(b),collections.Counter(map(chr,h)).most_common(),'DIFF',dict(c))
    for key in ex:
        open(f'ex_{i}_{key[0]}{key[2]}','w').write(','.join(map(str,ex[key][:300])))
