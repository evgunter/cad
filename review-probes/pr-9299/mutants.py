import subprocess, sys, os, re
S=os.environ['PROBE_SCRATCH']; WT=S+'/wt'  # WT: a worktree of the head under test; S/rows: the rows crate (README)
SOL=WT+'/crates/mesh/src/bounds/solid.rs'; AR=WT+'/crates/mesh/src/bounds/arith.rs'; BO=WT+'/crates/mesh/src/bounds.rs'
M=[
 ('M1 skip balance', SOL, "    balance(tris, coords)?;\n", "    let _ = balance(tris, coords);\n"),
 ('M2 skip coplanar overlap', SOL, "            return Err(self.overlap(a, b, k));", "            return Ok(None);"),
 ('M3a accept any k', SOL, "            if front != 0 {\n                return Err(Found::Winding {", "            if front != 0 && front == i64::MAX {\n                return Err(Found::Winding {"),
 ('M3b accept k=1 too', SOL, "            if front != 0 {\n                return Err(Found::Winding {", "            if front != 0 && front != 1 {\n                return Err(Found::Winding {"),
 ('M3c require k=1 (constant)', SOL, "            if front != 0 {\n                return Err(Found::Winding {", "            if front != 1 {\n                return Err(Found::Winding {"),
 ('M4 unsigned ray count', SOL, "            count += if g == Ordering::Greater { 1 } else { -1 };", "            count += if g == Ordering::Greater { 1 } else { 1 };"),
 ('M5 wedge check dropped', SOL, "        if fronts.iter().all(|&f| f == fronts[0]) {", "        if fronts.iter().all(|&f| f == fronts[0]) || true {"),
 ('M6 every touch a crossing', SOL, "        if fronts.iter().all(|&f| f == fronts[0]) {", "        if fronts.iter().all(|&f| f == fronts[0]) && arms.len() <= 2 {"),
 ('M7 every crossing a touch', SOL, "        let (ea, eb) = (edge_of(&sa), edge_of(&sb));\n", "        let (ea, eb) = (edge_of(&sa), edge_of(&sb));\n        if ea.is_none() || eb.is_none() { return Ok(None); }\n"),
 ('M8 decide on interval midpoint', AR, "    iv.sign().unwrap_or_else(|| exact().sign())", "    iv.sign().unwrap_or_else(|| { let _ = &exact; iv.estimate().partial_cmp(&0.0).unwrap_or(Ordering::Equal) })"),
 ('M11 no -0/+0 matching', BO, "narrowed[tri[k] as usize].map(|x| x + 0.0)", "narrowed[tri[k] as usize]"),
 ('M13 solids not read apart', BO, "            if patch.solid != solid {\n                continue;\n            }\n", "            if patch.solid != solid && false {\n                continue;\n            }\n"),
 ('M15 reversed-pair shortcut for any single contact', SOL, "        if let [ci] = group\n            && contacts[*ci].reversed\n        {", "        if let [ci] = group\n        {"),
 ('M16 class point may lie on others', SOL, "                .find(|o| self.held_by(o) == [t])", "                .find(|o| self.held_by(o).contains(&t))"),
 ('M17 has_area ignores collinear', SOL, "    (0..3).any(|i| sign!(cross_component(&t.p[0], &t.p[1], &t.p[2], i)) != Ordering::Equal)\n}", "    let _ = (0..3).any(|i| sign!(cross_component(&t.p[0], &t.p[1], &t.p[2], i)) != Ordering::Equal);\n    true\n}"),
]
env=dict(os.environ, CARGO_TARGET_DIR=S+'/tgt-rows')
only=sys.argv[1:] 
for name,path,old,new in M:
    if only and not any(name.startswith(o) for o in only): continue
    src=open(path).read()
    if src.count(old)!=1:
        print(f'## {name}: PATTERN COUNT {src.count(old)}', flush=True); continue
    open(path,'w').write(src.replace(old,new))
    try:
        r=subprocess.run(['cargo','test','--no-fail-fast'], cwd=S+'/rows', env=env, capture_output=True, text=True)
        out=r.stdout+r.stderr
        fails=sorted(set(re.findall(r'^test (\S+) \.\.\. FAILED',out,re.M)))
        errs=[l for l in out.splitlines() if l.startswith('error')][:2]
        print(f'## {name}: rc={r.returncode} {errs}', flush=True)
        for f in fails: print('   RED', f, flush=True)
        if r.returncode==0: print('   SURVIVED', flush=True)
    finally:
        open(path,'w').write(src)
