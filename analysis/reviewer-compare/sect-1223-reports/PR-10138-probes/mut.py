import subprocess,os,re,sys
W='/root/.local/share/cad-work/sect-r-proj/scratch/work'
C='crates/geom-core/src/spline/compose.rs';L='crates/geom-core/src/spline/locate.rs';B='crates/geom-core/src/spline/blossom.rs';P='crates/geom-brep/src/pcurve_cache/projected.rs';Q='crates/geom-brep/src/pcurve_cache.rs';N='crates/geom/src/curves/nurbs.rs'
M=[
('floors_restrict_again',Q,[("let controls = rows.controls(j);","let controls = projected::piece_controls(twin_net, geom_core::spline::ParamRange::new(range.0, range.1).unwrap());let _ = rows;")]),
('sched_whole_of_span0',Q,[("|| whole_rows.controls(i))","|| {let _ = i; whole_rows.controls(0)})")]),
('controls_not_over_w',C,[(" / w, w))",", w))")]),
('cut_keeps_cut_form',C,[("num: splice(&form.num, &fresh_form.num),","num: BernsteinSpans { spans: pieces.iter().map(|p| form.num.spans[p.span].clone()).collect(), ..splice(&form.num, &fresh_form.num) },")]),
('trait_poison_all',L,[("if window.len() != p + 1 || !read {","if window.len() != p + 1 || !read || windows.iter().any(|w| w.len() != p + 1) {")]),
('span_refuse_all',B,[("let rows = windows.map(|w| if w.len() == n { w } else { refused.as_slice() });","let all = windows.iter().all(|w| w.len() == n); let rows = windows.map(|w| if all { w } else { refused.as_slice() });")]),
('sweep_every_piece',P,[("                Some(sides) => between.push((k, sides.map(|(_, most)| most))),","                Some(sides) if false => between.push((k, sides.map(|(_, most)| most))),\n                Some(_) => hull = in_parts(k, hull),")]),
('sweep_ends_only',P,[("        for side in 0..4 {\n            let reach","        for side in 0..0 {\n            let reach")]),
('sweep_held_most',P,[("<= held[side].0)","<= held[side].1)")]),
('sweep_stop_on_poison_hull',P,[("held.is_some_and(|held| reach","held.is_none_or(|held| reach")]),
('sweep_drop_poison_piece',P,[("                None => hull = in_parts(k, hull),","                None => {}")]),
('sweep_piece_box_least',P,[("sides.map(|(_, most)| most)","sides.map(|(least, _)| least)")]),
('sweep_one_side_v_only',P,[("        for side in 0..4 {\n            let reach","        for side in 2..4 {\n            let reach")]),
('meters_by_value',N,[("Arc<OnceLock<geom_core::SupSpeed<T>>>","OnceLock<geom_core::SupSpeed<T>>"),("speed_sup: Arc::default()","speed_sup: OnceLock::new()")]),
]
env=dict(os.environ,CARGO_TARGET_DIR='/home/user/sect-r-proj-target',CARGO_PROFILE_DEV_DEBUG='0',CARGO_PROFILE_TEST_DEBUG='0')
sh=lambda c:subprocess.run(c,shell=True,cwd=W,env=env,capture_output=True,text=True)
only=sys.argv[1:]
for name,f,rs in [('none',None,[])]+M:
    if only and name not in only: continue
    sh('git checkout -q -f 164c93d7189; git clean -fdq')
    ok=True
    if f:
        s=open(f'{W}/{f}').read()
        for a,b in rs:
            if a not in s: ok=False; print(name,'NO MATCH',a[:50],flush=True)
            s=s.replace(a,b)
        open(f'{W}/{f}','w').write(s)
    if not ok: continue
    pk={'crates/geom/':'-p geom'}.get(f[:12] if f else '','-p geom-brep' if f and 'geom-brep' in f else '-p geom-core -p geom-brep')
    if name=='none': pk='-p geom-core -p geom -p geom-brep'
    r=sh(f'local-scripts/with-build-slot.sh -- cargo test --no-fail-fast --lib {pk} -- spline:: sweep_rows by_turn_rows one_reading_rows turn_rows curves::nurbs')
    o=r.stdout+r.stderr
    fails=sorted(set(re.findall(r'^test (\S+) \.\.\. FAILED',o,re.M)))
    print('==',name,'rc',r.returncode,re.findall(r'test result: .*?; .*?;.*?finished in \S+',o),'\n   ',fails[:12],len(fails), [l for l in o.splitlines() if l.startswith('error')][:4],flush=True)
sh('git checkout -q -f 164c93d7189; git clean -fdq')
