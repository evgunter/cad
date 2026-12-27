import re,subprocess,os,collections,glob
src=open('cmp2.py').read().split("C=collections")[0]; exec(src)
todo=[]
for f in sorted(glob.glob('o6/*.base')):
    A,B=rd(f),rd(f[:-4]+'head')
    for k in A.keys()&B.keys():
        a,b=A[k],B[k]
        if a!=b and a[:3]==b[:3]=='ERR' and 'EdgeInFace' in a: todo.append((k,b))
def run(B,fam,s,arm=None):
    e=dict(os.environ); 
    if arm: e['REVIEW_ARM']=arm
    r={}
    for l in subprocess.run([B,fam,s,str(int(s)+1)],env=e,capture_output=True,text=True).stdout.split('\n'):
        q=l.split(' ',2)
        if len(q)==3 and '/' in q[0]: r[q[0],q[1]]=q[2]
    return r
name=lambda v: re.match(r'(ERR \w+|\w+)',v)[1]
for (tag,op),b in sorted(todo):
    fam,s,st=tag.split('/',2); c=collections.Counter()
    for t in range(0,24):
        v=run('bin/ring.base',fam,s,f'/{st}:{t}').get((tag,op),'absent'); c[name(v) if v[:4]!='ERR ' or v[:60]!=b[:60] else 'SAME AS HEAD '+name(v)]+=1
    h=collections.Counter(name(run('bin/ring.head',fam,s,f'/{st}:{t}').get((tag,op),'absent')) for t in range(0,12))
    print(tag,op,'| head',name(b),dict(h),'| base turns',dict(c),flush=True)
