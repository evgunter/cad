import sys,glob,re,os
from collections import Counter
S='/tmp/claude-0/s/796588781816/scratchpad/'
def rd(p):
    d={};t={}
    for l in open(p,errors='replace'):
        if l.startswith('ROW'): k,v=l[4:].rstrip().split(' | ',1); d[k]=v
    for l in open(p+'.t',errors='replace'):
        if l.startswith('TIME'): _,x,k=l.split(None,2); t[k.strip()]=float(x)
    return d,t
tot=Counter(); st=[]
for tag in sys.argv[1:]:
    for f in sorted(glob.glob(S+tag+'/*.on')):
        a,ta=rd(f); b,tb=rd(f[:-3]+'.off'); n=os.path.basename(f)[:-3]
        c=[k for k in a if k in b]
        for k in c:
            x,y=a[k].split()[0],b[k].split()[0]; tot[(y,x)]+=1
            if x!=y and y=='Embedded': 
                tag2='KNOWN' if 'w=1.05' in k and 'WholeEdge' in a[k] else 'NEW'
                tot[tag2]+=1
                if tag2=='NEW': print('LOST',k,'|',a[k][:260])
        miss=len(set(b)-set(a)),len(set(a)-set(b))
        k=[q for q in ta if q in tb]
        st.append((sum(ta[q] for q in k),sum(tb[q] for q in k),n,len(k),max([ta[q] for q in k] or [0]),miss))
print(dict(tot))
st.sort(reverse=True)
print('sum on %.0f main %.0f'%(sum(s[0] for s in st),sum(s[1] for s in st)))
for s in st[:16]: print('%-24s n=%d on %.1f main %.1f dearest %.1f missing(on,main)=%s'%(s[2],s[3],s[0],s[1],s[4],s[5]))
print('incomplete:',[(s[2],s[5]) for s in st if s[5]!=(0,0)])
