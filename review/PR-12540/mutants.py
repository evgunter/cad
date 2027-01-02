def ed(p,rs):
    t=open(p).read()
    for a,b in rs:
        assert t.count(a)==1,(p,t.count(a),a); t=t.replace(a,b)
    open(p,'w').write(t+'\nfn mu(k: u32) -> bool {\n    std::env::var("RVMUT").is_ok_and(|v| v == k.to_string())\n}\n')
ed('crates/topo/src/offset_derive.rs',[
("        if rows.len() < 2 {\n","        if mu(1) { rows.truncate(1); }\n        if mu(2) && rows.len() > 1 { return Ok(Some(Err(SectionVerdict::NoBranch))); }\n        if rows.len() < 2 {\n"),
("            let within = nearest_sample(&held.row, near).1;","            let within = if mu(3) { 1e3 } else { nearest_sample(&held.row, near).1 };")])
ed('crates/step-import/src/build.rs',[
("    for end in if ends_it { [hi, lo] } else { [lo, hi] } {","    for end in if (ends_it && !mu(4)) || (!ends_it && mu(5)) { [hi, lo] } else { [lo, hi] } {"),
("    let middle = spec.carrier.mid_point(spec.t0, spec.t1);\n    let Some(Ok(topo::LevelRow","    let middle = if mu(13) { spec.carrier.eval(spec.t0) } else { spec.carrier.mid_point(spec.t0, spec.t1) };\n    let Some(Ok(topo::LevelRow"),
("    let ends = (held(t0, p_start), held(t1, p_end));","    let ends = (if mu(6) { t0 } else { held(t0, p_start) }, if mu(7) { t1 } else { held(t1, p_end) });"),
("    let ends = if ends.0 < ends.1 { ends }","    let ends = if ends.0 < ends.1 || mu(8) { ends }"),
("curve.eval(knot).distance(at) <= file.run_eps() / 16.0)?;","curve.eval(knot).distance(at) <= file.run_eps() / if mu(9) { 1.0 } else if mu(14) { 1e9 } else { 16.0 })?;"),
("    (ends_there(knot) || !ends_there(t)).then_some(knot)","    (ends_there(knot) || (!ends_there(t) && !mu(11)) || mu(10)).then_some(knot)"),
("knot_beside(&turn, from, vertex, file)","knot_beside(&turn, from, if mu(12) { None } else { vertex }, file)"),
])
