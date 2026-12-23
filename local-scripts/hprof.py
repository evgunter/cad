import re,sys,collections
d=collections.defaultdict(lambda:[0,0.0,0.0]+[0.0]*6)
for l in open(sys.argv[1],errors='replace'):
    if '\tHEADPROF' not in l: continue
    m=re.search(r'HEADPROF ([\d.]+) (\S+) (\S+) trims (\S*) laps \[(.*)\]',l); a=d[(m[2],m[3],'+'.join(sorted(set(m[4].split('+')))))]
    a[0]+=1;a[1]+=float(m[1]);a[2]=max(a[2],float(m[1]))
    for i,v in enumerate(m[5].split(',')): a[3+i]+=float(v)
print('n total max | edge n,s surface n,s middle n,s')
for k,a in sorted(d.items(),key=lambda z:-z[1][1])[:20]: print(k,a[0],round(a[1],1),round(a[2],2),'|',*[round(x,1) for x in a[3:]])
