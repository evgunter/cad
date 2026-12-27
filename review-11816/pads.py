import re,sys
def rd(f):
    o,t={},{}
    for l in open(f):
        m=re.match(r'CASE (\d+) \| (.*)',l)
        if m:t[m[1]]=m[2]
        m=re.match(r'  (\d+) (\S+?)(\d) (\d+)ms V (\S+) ±(\S+)',l)
        if m:o[m[1],m[2],m[3]]=(int(m[4]),float(m[5]),float(m[6]))
    return o,t
(a,t),(b,_)=rd(sys.argv[1]),rd(sys.argv[2]);n=0
for k in a:
    if k in b and b[k][2] and a[k][2]>1.001*b[k][2]:
        n+=1;print(k,'pad',a[k][2],b[k][2],'V',a[k][1],b[k][1],'ms',a[k][0],b[k][0],t[k[0]][:120])
r=sorted(a[k][2]/b[k][2] for k in a if k in b and b[k][2]);print('wider',n,'of',len(r),'quantiles',[('%.2g'%r[int(q*(len(r)-1))]) for q in(0,.1,.25,.5,.9,1)])
s=sorted((a[k][0]/b[k][0],k,a[k][0],b[k][0]) for k in a if k in b and b[k][0]>100);print('slowest',s[-4:],'fastest',s[:2])
