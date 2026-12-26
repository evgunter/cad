import re,collections,glob,os
def load(f):
    o=collections.defaultdict(dict)
    for l in open(f):
        m=re.match(r'ORDER (\S+) (\[.*?\]) (\w+) ?(.*)$',l)
        if m:o[m[1]][m[2]]=(m[3],m[4])
    return o
T={k:collections.Counter() for k in('pr','main')};bad=[]
for f in sorted(glob.glob('pb/new_*')):
    n=load(f)
    for w in('pr','main'):
        p=load(f.replace('new_',w+'_'));t=collections.Counter();miss=0
        for c in n:
            for o,(v,s) in n[c].items():
                if o not in p.get(c,{}): miss+=1;continue
                q=p[c][o]; same='' if q[0]!=v or v!='WRONG' or q[1]==s else ' (other names)'
                t[q[0]+'>'+v+same]+=1
                if q[0]!='REFUSED' and v in('REFUSED','PANIC') or q[0]=='right' and v!='right': bad.append((w,c,o,q[0],v,s[:200]))
        T[w]+=t;print(os.path.basename(f),w,dict(t),'missing',miss)
for w in T:print(w,sum(T[w].values()),dict(T[w]))
print(len(bad));[print(b) for b in bad[:20]]
