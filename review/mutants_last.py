import subprocess,os,re,sys
W=sys.argv[1]; S=os.path.dirname(W)
E='crates/profile/src/path/ellipse.rs';P='crates/profile/src/path.rs';L='crates/profile/src/lift.rs';H='crates/profile/src/path/shape.rs';G='crates/profile/src/seg.rs'
M=[('along not normalized by its ratio',E,'unit_from_components(along.x, along.y, tol)?','geom_core::UnitVec2::normalized(along)'),
]
env=dict(os.environ,CARGO_INCREMENTAL='1',CARGO_TARGET_DIR=S+'/mt')
for n,f,a,b in M:
    p=W+'/'+f; o=open(p).read()
    if a:
        c=o.count(a)
        if c!=1: print(n,'!! matches',c,flush=True); continue
        open(p,'w').write(o.replace(a,b))
    r=subprocess.run(['/home/user/cad/local-scripts/with-build-slot.sh','--','cargo','test','-p','profile','--test','all','--lib'],cwd=W,env=env,capture_output=True,text=True)
    r2=r
    out=r.stdout
    fails=re.findall(r'^test (\S+) \.\.\. FAILED',out,re.M)
    if 'error: could not compile' in r.stderr or 'error[' in r.stderr: print(n,'BUILD FAIL',r.stderr[-600:],flush=True)
    else: print(n,'| failed',len(fails),fails[:8],re.findall(r'test result.*?;.*?;',out),flush=True)
    open(p,'w').write(o)
