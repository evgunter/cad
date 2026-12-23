import sys,re,collections
C=collections.defaultdict(collections.Counter)
for l in open(sys.argv[1]):
    b,t,T,n,c,x=l.rstrip('\n').split('\t'); 
    if len(sys.argv)>2 and not re.search(sys.argv[2],t): continue
    head,*ex=x.split(' @@ '); w=re.search(r'arm: (\w+)|stop: (\w+)|kind: (\w+)|why: (\w+)',head); sh=re.search(r'shared: (\w+)',head)
    C[t][re.sub(r'\w+Key\(\w+\)=','',c),next((z for z in w.groups() if z),'?') if w else head[:60],sh[1] if sh else '',tuple(''.join(re.findall(r'\):(\S+)',e)[:2]) for e in ex if e.startswith('stuck'))]+=1
for t in C:
    print(t.split('::')[-1][:70]); [print('   ',n,*k) for k,n in C[t].most_common(8)]
