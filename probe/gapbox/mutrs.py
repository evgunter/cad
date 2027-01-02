import subprocess,os,re
R='/home/user/mut-wt'; S='/home/user/cad/'; F='crates/topo/src/chord_join.rs'
A="ask_in_turn(RingPathRead::RingSide, [()], asked, |&(_, ending)| ending)"
M=[('path-kept',A,"{ let _ = |&(_, ending): &(JoinError, _)| -> Result<AttemptEnd, Aborts> { ending }; asked(()) }"),
('tied-as-unsaid',"Self::Tied => (Sign::Zero, tied(Sign::Positive))","Self::Tied => (Sign::Zero, tied(Sign::Negative))"),
('sides-alike',"Self::Out => (Sign::Positive, [None, None])","Self::Out => (Sign::Negative, [None, None])"),
('unsaid-silent',"let asked = |()| match read().map(Option::transpose) {","#[allow(clippy::disallowed_methods)]\n    let asked = |()| match geom_core::k_stats::detached(&read).0.map(Option::transpose) {"),
('first-path-only',"    let reading = climb(Answering::Any, items, |item| {","    let reading = climb(Answering::First, items, |item| {"),
]
subprocess.run('git fetch -q /home/user/cad ring-side && git checkout -q -f --detach FETCH_HEAD; git clean -fdq crates',shell=True,cwd=R)
env=dict(os.environ,CARGO_TARGET_DIR='/home/user/ordn-target',RUST_MIN_STACK='8388608',CARGO_PROFILE_DEV_DEBUG='0',CARGO_PROFILE_TEST_DEBUG='0',CARGO_BUILD_JOBS='2',CARGO_INCREMENTAL='0')
base=open(S+F).read()
for n,a,b in M:
    if base.count(a)!=1: print(n,'SITE',base.count(a),flush=True); continue
    open(R+'/'+F,'w').write(base.replace(a,b))
    c=['flock','/tmp/cad-build.lock','cargo','nextest','run','-p','topo','--lib','wall_ring_rows','chord_join::tests','--no-fail-fast']
    o=subprocess.run(c,cwd=R,env=env,capture_output=True,text=True).stderr
    m=re.search(r'Summary.*',o); print(n,'|',m[0] if m else o[-900:],'|',sorted(set(re.findall(r'FAIL \[.*?\) (\S+ \S+)',o))),flush=True)
open(R+'/'+F,'w').write(base); print('DONE')
