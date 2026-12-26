import sys,collections
t=collections.Counter(); ex={}
for a,b in zip(open(sys.argv[1]),open(sys.argv[2])):
    ha,ra=a.split(' | ',1); hb,rb=b.split(' | ',1); assert ha==hb
    k,place,door=ha.split()[:3]
    how='same' if ra==rb else ra[:2]+'->'+rb[:2]
    fam=int(k)%3
    t[(door,('drawn','through','off')[fam],how)]+=1
    if how!='same': ex.setdefault((door,how),[]).append((ha,ra.strip()[:700],rb.strip()[:700]))
for k in sorted(t): print(k,t[k])
for k,v in ex.items():
    print('==',k,len(v))
    for e in v[:2]: print('  ',e[0],'\n     base',e[1],'\n     head',e[2])
