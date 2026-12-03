import re,sys,collections
def load(f):
    gates=collections.defaultdict(list); done={}
    for l in open(f,errors='replace'):
        m=re.match(r'^TMPGATE test=(\S+) (.*)$',l)
        if m:
            body=re.sub(r' ms=\d+','',m.group(2)); gates[m.group(1)].append(body)
        m=re.match(r'^test (\S+) \.\.\. (ok|FAILED)',l)
        if m: done[m.group(1)]=m.group(2)
    return gates,done
gb,db=load('wide-before.log'); ga,da=load('wide-after.log')
both=set(db)&set(da)
# gate test= names may differ from libtest names; compare by gate test key for keys whose libtest test is done in both
moved=[];same=0;asks=0;verd=collections.Counter()
for k in set(gb)|set(ga):
    if not any(k.split('::')[-1] in t for t in both): continue
    b=sorted(gb.get(k,[]));a=sorted(ga.get(k,[]))
    if b==a: same+=1; asks+=len(a); verd.update(re.search(r'verdict=(\w+)',x).group(1) for x in a)
    else: moved.append((k,len(b),len(a)))
print('tests done both',len(both),'gate keys same',same,'asks',asks,verd)
print('status differ',[t for t in both if db[t]!=da[t]])
for m in moved[:20]: print('MOVED',m)
