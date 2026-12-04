import subprocess, sys, os, re
P='/home/user/clc-unit/crates/topo/src/injective.rs'
orig=open(P).read()
M = {
 'M0 no reading for a straight other edge': [("        if line(o) {\n            let regular","        if false && line(o) {\n            let regular")],
 'M1 leaves_line from V skipped': [("""    leaves_line(
        c.vertex,
        &walked,""","""    let _ = leaves_line(
        c.vertex,
        &walked,"""),("""        point(vm),
        band,
    )?;
    if let Some(f) = &second {""","""        point(vm),
        band,
    );
    if let Some(f) = &second {""")],
 'M1F leaves_line from V-prime skipped': [("        f.leaves(&walked, &f.path, (held, sigma), point(vm_far), band)?;","        let _ = f.leaves(&walked, &f.path, (held, sigma), point(vm_far), band);")],
 'MF F not admitted': [("&[c.read, c.other], &[c.vertex, far_o], band)","&[c.read, c.other], &[c.vertex], band)")],
 'MA every vertex admitted': [("""    let near = Local::of(piece.boundary, reach.ball(), band);
    let mut beside = walls_beside(piece, &near, edges, vertices)?;
    beside.extend(walls_beside(piece, piece.local, edges, vertices)?);""","""    let near = Local::of(piece.boundary, reach.ball(), band);
    let _ = vertices;
    let all: Vec<VertexKey> = near.vertices.iter().chain(piece.local.vertices.iter()).copied().collect();
    let mut beside = walls_beside(piece, &near, edges, &all)?;
    beside.extend(walls_beside(piece, piece.local, edges, &all)?);""")],
 'MS wall_past non-strict': [("""            lo > line.hi()
        } else {
            hi < line.lo()""","""            lo >= line.hi()
        } else {
            hi <= line.lo()""")],
 'MU wall_past one ulp into the face': [("""            lo > line.hi()
        } else {
            hi < line.lo()""","""            lo > line.hi().next_up()
        } else {
            hi < line.lo().next_down()""")],
 'MR walls over R alone': [("|h: &ChartCurve, span| wall_past(h, span, periodic, (wx, wy), side, line);","|h: &ChartCurve, span| wall_past(h, span, periodic, (reach.x, reach.y), side, line);")],
 'ML O walked over R alone': [("""    leaves_line(
        c.vertex,
        &walked,""","""    leaves_line(
        c.vertex,
        &reach,""")],
 'MLF O-prime walked over R alone': [("        f.leaves(&walked, &f.path,","        f.leaves(&reach, &f.path,")],
 'MD chart defences of R alone': [("        let (hx, hy) = hull_of((x, y), cell);","        let (hx, hy) = (x, y);")],
 'M5 F-prime not admitted': [("&[c.vertex, far_o, f.vertex, f.far],","&[c.vertex, far_o, f.vertex],")],
 'MB line corner before the clips': [("""    // The face lies within its extent's copy: the rectangle starts as the
    // cell clipped to it,""","""    if !piece.whole {
        let walls: Vec<usize> = piece.local.edges.iter().copied().filter(|&i| b.edges.get(i).is_some_and(|e| e.arc.is_some() && !seam(e))).collect();
        if let Some(c) = corner_of(b, &walls, near_edges, near_vertices, &piece.local.vertices) {
            if let Some(Ok(p)) = present_corner(piece, c, sheet, near_edges, near_vertices, band) {
                return Ok(p);
            }
        }
    }
    // The face lies within its extent's copy: the rectangle starts as the
    // cell clipped to it,""")],
}
sel = sys.argv[1:] or list(M)
env=dict(os.environ, CARGO_TARGET_DIR='/home/user/clc-unit-target')
try:
    for name in sel:
        s=orig
        for a,b in M[name]:
            assert s.count(a)==1,(name,a[:60],s.count(a))
            s=s.replace(a,b)
        open(P,'w').write(s)
        r=subprocess.run(['cargo','nextest','run','-p','topo','--lib','-E','test(/^injective::/)','--no-fail-fast'],cwd='/home/user/clc-unit',env=env,capture_output=True,text=True)
        out=r.stdout+r.stderr
        fails=sorted(set(re.findall(r'FAIL \[.*?\] \(\s*\d+/\d+\) topo (\S+)',out)))
        summ=re.findall(r'Summary.*',out)
        if not summ: print(name,'BUILD?',out[-1500:])
        print(f'{name}: {len(fails)} red  {summ[-1] if summ else ""}',flush=True)
        for f in fails: print('   ',f,flush=True)
finally:
    open(P,'w').write(orig)
