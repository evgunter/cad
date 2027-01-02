import subprocess,os,re
R='/home/user/mut-wt'; P='crates/geom-brep/src/conic_bend.rs'
subprocess.run('git fetch -q /home/user/cad fix11980 && git checkout -q -f --detach FETCH_HEAD; git clean -fdq crates',shell=True,cwd=R)
b=open(R+'/'+P).read()
env=dict(os.environ,CARGO_TARGET_DIR='/home/user/ordn-target',CARGO_PROFILE_DEV_DEBUG='0',CARGO_PROFILE_TEST_DEBUG='0',CARGO_BUILD_JOBS='2',CARGO_INCREMENTAL='0')
for n,x,y in [('slack off the lift alone','lift.height - slack','lift.signed.abs() - slack'),('no slack','lift.height - slack','{ let _ = slack; lift.height }'),('added','lift.height - slack','lift.height + slack'),('twice','lift.height - slack','lift.height - slack - slack'),('silent','let _ = past.answers(SizedPass::Positive);','drop(past);'),('always','let _ = past.answers(SizedPass::Positive);','let _ = past.rests();'),('off record','let _ = past.rests();','drop(past);'),('alone unasked','if alone.prunes(SizedPass::Positive).is_some() {','if alone.prunes(SizedPass::Positive).is_some() || true {')]:
    assert b.count(x)==1,(n,b.count(x)); open(R+'/'+P,'w').write(b.replace(x,y))
    o=subprocess.run('flock /tmp/cad-build.lock cargo nextest run -p geom-brep --lib conic_bend --no-fail-fast',shell=True,cwd=R,env=env,capture_output=True,text=True).stderr
    m=re.search('Summary.*',o); print(n,'|',m[0] if m else o[-500:],sorted(set(re.findall(r'FAIL \[.*?\) \S+ (\S+)',o))),flush=True)
open(R+'/'+P,'w').write(b); print('MDONE')
