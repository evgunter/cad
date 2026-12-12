import subprocess, os, sys, re, collections
sys.path.insert(0,'/home/user/review-scratch/mut')
src=open('/home/user/review-scratch/mut/mut.py').read()
ns={}
exec(src.split("names = sys.argv[1:]")[0], ns)   # W, F, ORIG, M
W,F,ORIG,M=ns['W'],ns['F'],ns['ORIG'],ns['M']
d='/home/user/review-scratch/battery'
def load(p): return {l.split(' # ')[0]: [x.strip() for x in l.rstrip('\n').split(' # ')[1:]] for l in open(p)}
for n in sys.argv[1:]:
    s=ORIG
    for a,b in M[n]:
        assert s.count(a)==1; s=s.replace(a,b)
    open(F,'w').write(s)
    for name,eps in (('m_1_9','1e-9'),('t_tiny','1e-9'),('m_1_12','1e-12'),('m_c_6','1e-6')):
        env=dict(os.environ,CARGO_TARGET_DIR='/home/user/review-target-mut',CAD_TOLERANCE_EPS=eps,REVIEW_BODIES=f'{d}/{name}.spec',REVIEW_OUT=f'{d}/{name}.{n}')
        subprocess.run(['cargo','nextest','run','--profile','ci','-p','geom-brep','-E','test(zz_review_battery)'],cwd=W,env=env,capture_output=True,text=True)
        o,h,m=load(f'{d}/{name}.oracle'),load(f'{d}/{name}.head'),load(f'{d}/{name}.{n}')
        c=collections.Counter(); ex={}
        for k in o:
            if k.startswith('corner-rL'): continue
            al=o[k][-1].split(' / ')
            def cls(r):
                if r.startswith('Ok('): return 'right' if r[3:-1] in al else 'WRONG'
                mm=re.search(r'what: "([^"]*)"',r); return 'refused:'+(mm.group(1) if mm else 'Escalated')
            key=(cls(h[k][0]),cls(m[k][0]),'same' if h[k]==m[k] else 'DIFF')
            c[key]+=1; ex.setdefault(key,k)
        print(n,name,'(head class, mutant class, outputs):')
        for key,v in sorted(c.items(),key=lambda x:-x[1]):
            if key[2]=='DIFF' or key[1]=='WRONG': print('    ',v,key,ex[key])
        print('     identical outputs:',sum(v for k,v in c.items() if k[2]=='same'),'of',sum(c.values()))
open(F,'w').write(ORIG)
