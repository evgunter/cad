import subprocess,sys,os
R='/home/user/rv-d/'; Q='crates/geom-brep/src/props/quad/'
M=[
('rest-dropped on strips', Q+'rational.rs','let rest = widen(Interval::zero(), boundary_defect * p_bound);','let rest = widen(Interval::zero(), if strips.is_some() { 0.0 } else { boundary_defect * p_bound });'),
('certified filter dropped', Q+'rational.rs','flux.filter(|flux| flux.is_certified()),','flux,'),
('next_cost loses the try', Q+'rational.rs','next_cost: tried[j] + W','next_cost: W'),
('answered cell charged nothing', Q+'rational.rs','self.weight + panels * series::W_PANEL,\n        )','0 * panels,\n        )'),
('round cost loses the tries', Q+'rational.rs','round_cost(rect, (knots_u, knots_v), round) + tries * spans.0.len() * spans.1.len()','{ let _ = tries; round_cost(rect, (knots_u, knots_v), round) }'),
('inner rule two orders short', Q+'rational.rs','let nc = exact_inner(kv_v.degree())?;','let nc = if kv_v.degree() > 1 { exact_inner(kv_v.degree() - 1)? } else { exact_inner(1)? };'),
('remainder dropped in the sum', Q+'series.rs','total = total + value + remainder;','total = total + value;'),
('share dropped', Q+'strip.rs','let scale = sc * *wv_k * part.share();','let scale = sc * *wv_k;'),
('settles far too soon', Q+'series.rs','1.0 / (1u64 << 46) as f64','1.0 / (1u64 << 26) as f64'),
('trim always reads its area bounds', Q+'trimmed.rs','Some(face) if face.settled => AreaReads::Held,','Some(face) if face.settled && false => AreaReads::Held,'),
('weights nearly still taken as still', Q+'net.rs','.is_some_and(|w| row.iter().all(|&x| one_number(x) == Some(w)))','.is_some_and(|w| row.iter().all(|&x| one_number(x).is_some_and(|x| (x - w).abs() <= 1e-9 * w)))'),
]
env=dict(os.environ,CARGO_TARGET_DIR='/home/user/rv-mut',CARGO_PROFILE_DEV_DEBUG='0',CARGO_INCREMENTAL='0',CARGO_BUILD_JOBS='2',CAD_TOLERANCE_EPS='1e-9')
sel=sys.argv[1:] 
def run(name):
    b=subprocess.run(['cargo','test','-q','--no-run','-p','geom-brep'],cwd=R,env=env,capture_output=True,text=True)
    if b.returncode: print('MUT',name,'| BUILD',[l for l in b.stderr.splitlines() if 'error' in l][:4],flush=True); return
    red=set()
    for args in (['--lib','--','props::quad::rational','props::quad::patch','props::quad::run','props::quad::series','iso_rows','props::quad::net','props::quad::trimmed::tests::a_'],['--test','all','--','cert5','review_6092','review_r1_rational']):
        t=subprocess.run(['cargo','test','-q','-p','geom-brep']+args+['--test-threads=3'],cwd=R,env=env,capture_output=True,text=True)
        red|={l.split()[0] for l in t.stdout.splitlines() if l.startswith('    ') and '::' in l and len(l.split())==1}
    print('MUT',name,'| red',len(red),sorted(red)[:9],flush=True)
if not sel or 'base' in sel: run('none')
for n,(name,f,a,b) in enumerate(M):
    if sel and str(n) not in sel: continue
    s=open(R+f).read(); c=s.count(a)
    if c<1: print('MUT',name,'NOT FOUND',flush=True); continue
    open(R+f,'w').write(s.replace(a,b,1))
    try: run(name)
    finally: open(R+f,'w').write(s)
