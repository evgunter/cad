import subprocess,os,re,sys,collections
B=sys.argv[1]; D=[a.split(':') for a in sys.argv[2:]] or [('holes',139),('holes',210),('holes',759),('holes',5015),('corners',171),('tilt',1067),('tilt',5158)]
def run(f,s,arm=None):
    e=dict(os.environ); 
    if arm: e['REVIEW_ARM']=arm
    p=subprocess.run([B,f,str(s),str(s+1)],env=e,capture_output=True,text=True)
    r={}
    for l in p.stdout.split('\n'):
        q=l.split(' ',2)
        if len(q)==3 and '/' in q[0]: r[q[0].split('/',2)[2],q[1]]=re.sub(r'^BODY [0-9a-f]+/\S+ ','BODY ',q[2]) if q[2].startswith('BODY') else q[2][:110]
    return r,p.stderr
for f,s in D:
    s=int(s); base,err=run(f,s); steps=sorted({k[0] for k in base}); diff=collections.Counter(); n=0
    print('==',f,s,'refuses:',[(k,v[:75]) for k,v in base.items() if v.startswith('ERR')])
    z=[l for l in err.split('\n') if l.startswith('ZR')]; print('\n'.join('   '+l[:700] for l in z[:3]))
    for st in steps:
        for t in range(1,13):
            r,_=run(f,s,f'/{st}:{t}'); n+=1
            for k in base:
                a,b=base[k],r.get(k,'absent')
                if a!=b: diff[k,a[:60],b[:75]]+=1
    print('  ',n,'turns; answers that differ:',sum(diff.values())); [print('    ',v,k) for k,v in diff.most_common(8)]
