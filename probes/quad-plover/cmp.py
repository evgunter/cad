import re,sys
def rd(f):
    d={}; b=[]; 
    for l in open(f):
        if l.startswith('batch'): b.append(int(re.search(r'spent=(\d+)',l)[1])); continue
        m=re.match(r'(\S+) @(\S+): \[([\d. ]+)\] ms (\w+)(.*)',l)
        if m:
            iv=[tuple(map(float,x)) for x in re.findall(r'\(([-\d.e]+), ([-\d.e]+)\)',m[5])]
            k=(m[1],m[2]); 
            while k in d: k=k+('x',)
            d[k]=(float(m[3]),m[4],iv,len(b),b[-1]-b[0] if b else 0); b=[]
    return d
S=sys.argv[1]
r={w:[rd(f'{S}/{w}_sweep{i}.txt') for i in (1,2)] for w in('head','base')}
h,b=r['head'][0],r['base'][0]
print(len(h),len(b)); tot=[0,0]; rows=[]
for k in h:
    if k not in b: print('only head',k); continue
    H,B=h[k],b[k]
    if H[1]!=B[1]: print('STOP',k,H[1],B[1])
    for x,y in zip(H[2],B[2]):
        if not (x[0]<=y[1] and y[0]<=x[1]): print('DISJOINT',k,x,y)
    if len(H[2])==2 and len(B[2])==2:
        wa,wb=[z[2][1][1]-z[2][1][0] for z in(H,B)]
        if wa>wb*1.001: print('WIDER AREA',k,wa,wb)
    if H[3]!=B[3]: print('ROUNDS',k,H[3],B[3])
    t=[min(z[k][0] for z in r[w]) for w in('head','base')]
    tot[0]+=t[0]; tot[1]+=t[1]; rows.append((t[0]-t[1],t[0]/max(t[1],.05),k,t))
rows.sort()
print('total ms',tot)
for x in rows[:6]+rows[-14:]: print('%+.1f x%.2f'%x[:2],x[2][:2],x[3])
