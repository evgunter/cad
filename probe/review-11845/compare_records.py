import re,sys
def load(f):
    d={}
    for l in open(f):
        if l.startswith('BOX'):
            m=re.match(r'BOX (\S+) (Pose \{.*?\}) (Ok\(\(\)\)|Err\("[^"]*"\)) (\w+) v(\d+) o(\d+)(.*)',l)
            mem=re.findall(r'\| (Ok|[\w.]+)( UNSOUND)? same=(\w+) apart=([\d.e+-]+|NaN)',m[7])
            d[(m[1],m[2])]=(m[3],m[4],int(m[5]),int(m[6]),mem)
    return d
h,b=load(sys.argv[1]),load(sys.argv[2])
n=dict(both=0,ans=0,refdiff=0,uns=0)
import collections
g=collections.Counter()
for k in h:
    if k not in b: continue
    H,B=h[k],b[k]; n['both']+=1
    if H[0]!=B[0]: n['ans']+=1; print('ANSWER',k,H[0],B[0])
    if not H[0].startswith('Ok') and H[1]!=B[1]: n['refdiff']+=1; print('REFUSAL RECORD',k)
    for i,(x,y) in enumerate(zip(H[4],B[4])):
        if x[1]: n['uns']+=1; print('UNSOUND',k)
        if H[0].startswith('Ok') and x[0]=='Ok':
            g[('alike on head',x[2],'alike on main',y[2],'main open',B[3]>0)]+=1
            if float(x[3])>1e-6 and x[2]=='true': print('SIDES APART, alike on head',k,'member',i,'main: same',y[2],'box open on main',B[3],'head',H[3])
print(n); [print(x) for x in g.items()]
