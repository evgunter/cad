import glob,os,collections
from tab import rd
sec=lambda f:float(next(l for l in open(f) if l.startswith('ROW ')).rstrip().rsplit('|',1)[1])
A=collections.defaultdict(lambda:[0,0,0,0,0.,0.]); D=[]
for f in glob.glob('/home/user/swp-out/e1/*.main'):
    n=os.path.basename(f)[:-5]; d=n.split('#')[0]; m=rd(f); a=rd(f[:-5]+'.all'); r=A[d]; r[0]+=1
    if m[0]=='none': r[3]+=1; D.append((n,'MAIN none',m[1]))
    if m[0]!='cert': continue
    r[1]+=1
    if a and a[0]=='cert': r[2]+=1; r[4]+=sec(f); r[5]+=sec(f[:-5]+'.all')
    else: D.append((n,a))
    if a and a[1]!=m[1]: D.append((n,m[1],a[1]))
T=[0]*6
print('doc                         vars main tree none  main_s tree_s ratio')
for d,r in sorted(A.items()):
    T=[x+y for x,y in zip(T,r)]
    if r[1]: print(f'{d:27} {r[0]:4} {r[1]:4} {r[2]:4} {r[3]:4} {r[4]/max(r[2],1):6.1f} {r[5]/max(r[2],1):6.1f} {r[5]/max(r[4],.01):5.2f}')
print(T,T[5]/T[4]); print(D[:20])
