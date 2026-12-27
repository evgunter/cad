import subprocess,re,sys,itertools
sys.path.insert(0,'.')
src=open('bd.py').read().split("for p in sorted(glob.glob('scan*.main'))")[0]; exec(src)
def docs(f='corner.docs'):
    r={}
    for t in ("\n"+open(f).read()).split("\n==")[1:]:
        h,*b=t.strip('\n').split('\n'); r[h.split()[0]]=b
    return r
def run(w,ds):
    t='\n'+'\n'.join(f'=={k} x\n'+'\n'.join(b) for k,b in ds.items())+'\n'
    o=subprocess.run([{'main':'target-probeC','stack':'target-probeB'}[w]+'/debug/names'],input=t,capture_output=True,text=True).stdout
    open('/tmp/mini.out','w').write(o); r={}
    A=d('/tmp/mini.out')
    for k,ls in A.items():
        if not k.strip(): continue
        x=last(ls)
        r[k.split()[0]]=(''.join(sorted('B' if top(n) else '-' for n in x[0].values())) if x else 'x') if k.strip() else ''
    return r
if __name__=='__main__':
    D=docs(); 
    for q,w in (('w2036','stack'),('w1752','main'),('w269','main'),('w858','main'),('w996','main'),('w9','main')):
        base=D[q+'v0']; T={'base':base}
        for i,l in enumerate(base):
            if l.startswith('prism'):
                p=l.split(); c=p[3:]
                for t in range(1,len(c)):
                    b=list(base); b[i]=' '.join(p[:3]+c[t:]+c[:t]); T[f's{i-1}t{t}']=b
        r=run(w,T); print(q,w,r)
