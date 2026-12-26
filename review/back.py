"after the recourse: is each refused loop still wrong by the judge?"
import sys,collections; sys.path.insert(0,__import__('os').path.dirname(__import__('os').path.abspath(__file__)))
from judge import *
eps=float(sys.argv[2]); T=collections.Counter(); ex={}
def w(l):
    t,f,i,r,fnd,un,l=judge(l)
    c='still crosses' if [x for x in fnd if x[0]>10*eps and x[2]>10*eps] else 'now sound'
    if c=='now sound' and [x for x in fnd if x[0]>10*eps]: c='now thin'
    return t,c,re.split(r'[({]',f)[0] if not f.startswith('Escal') else f[:60],l
with Pool(4) as p:
    for t,c,f,l in p.imap(w,open(sys.argv[1]),64):
        k=(t.split(',')[0],t.split(',')[1],c,f); T[k]+=1; ex.setdefault(k,[]).append(l)
for k,v in sorted(T.items()): print(v,*k,sep='\t')
if len(sys.argv)>3:
    for k,v in ex.items():
        if k[2]=='now sound' and k[3]!='VALID': print(k,v[0].strip()[:600])
