import re
src=open('mut.py').read().split("env=dict")[0]; exec(src)
env=dict(os.environ,CARGO_TARGET_DIR='/home/user/sect-r-proj-target',CARGO_PROFILE_DEV_DEBUG='0',CARGO_PROFILE_TEST_DEBUG='0',CARGO_PROFILE_DEV_OPT_LEVEL='1',CARGO_PROFILE_TEST_OPT_LEVEL='1')
sh=lambda c:subprocess.run(c,shell=True,cwd=W,env=env,capture_output=True,text=True)
D={n:(f,r) for n,f,r in M}
def apply(names):
    sh('git checkout -q -f 164c93d7189; git clean -fdq')
    for n in names:
        f,rs=D[n]; s=open(f'{W}/{f}').read()
        for a,b in rs: assert a in s; s=s.replace(a,b)
        open(f'{W}/{f}','w').write(s)
for names in [['sweep_one_side_v_only'],['sched_whole_of_span0'],['sweep_held_most','sweep_stop_on_poison_hull','sweep_drop_poison_piece']]:
    apply(names)
    r=sh('local-scripts/with-build-slot.sh -- cargo test --no-fail-fast -p geom-brep --lib --tests')
    o=r.stdout+r.stderr
    print('==',names,'rc',r.returncode,re.findall(r'test result: .*?; .*?;.*?finished in \S+',o),sorted(set(re.findall(r'^test (\S+) \.\.\. FAILED',o,re.M)))[:20],[l for l in o.splitlines() if l.startswith('error')][:3],flush=True)
# does the azimuth-blind mutant give wrong boxes?
apply(['sweep_one_side_v_only'])
