import re,collections
F={'1228':'b52231440220.log','1229':'b52457101177.log','1230':'b52686364831.log','1231':'1231-fullsuitebuildoncearchivedoc-testsslow-setnameswasm32.log','0101':'0101-fullsuitebuildoncearchivedoc-testsslow-setnameswasm32.log'}
T={}
for n,f in F.items():
    c=collections.Counter(); s=0; procs=0; first={};last={}
    for l in open(f,errors='replace'):
        m=re.search(r'\[sample\] .* load=\S+ (.*)',l)
        if not m: continue
        s+=1
        for x in m[1].split():
            k=x.rsplit(':',1)[0]; c[k]+=1; procs+=1; first.setdefault(k,s); last[k]=s
    T[n]=(s,procs,c,first,last)
print('samples',{n:t[0] for n,t in T.items()},'rustc-min',{n:t[1] for n,t in T.items()})
for k,v in T['0101'][2].most_common(26): print(f'{k:28}',*(f"{t[2][k]:4}[{t[3].get(k,0):3}-{t[4].get(k,0):3}]" for t in T.values()))
