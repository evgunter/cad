"""Review mutants of the spheroid kind, all in one build, one chosen by REVIEW_MUTANT.
Run from the worktree's root on the clean tree; `git checkout crates/{geom,geom-brep,topo}/src` undoes it."""
import re
def edit(path, *pairs):
    s = open(path).read()
    for old, new in pairs:
        assert s.count(old) >= 1, (path, old)
        s = s.replace(old, new, 1)
    open(path, 'w').write(s)
HELP = '\n#[doc(hidden)]\n#[allow(missing_docs, clippy::disallowed_methods)]\npub fn review_mutant(k: &str) -> bool {\n    std::env::var("REVIEW_MUTANT").as_deref() == Ok(k)\n}\n'
for c in ("geom", "geom-brep", "topo"):
    p = f"crates/{c}/src/lib.rs"; s = open(p).read(); open(p, 'w').write(s + HELP)
M = lambda k: f'crate::review_mutant("{k}")'
SPH = "matches!(surface, Surface::Spheroid { .. })"
def head(path, sig_re, body):
    s = open(path).read(); m = re.search(sig_re, s, re.S); assert m, (path, sig_re)
    i = m.end(); open(path, 'w').write(s[:i] + "\n    " + body + s[i:])
T = "crates/topo/src/"; G = "crates/geom-brep/src/"
head(T+"injective.rs", r"pub\(crate\) fn periodic<T: Real>\([^{]*\{", f"if {M('t1')} && {SPH} {{ return false; }}")
head(T+"injective.rs", r"fn on_canonical_sheet\([^{]*\{", f"if {M('t2')} && {SPH} {{ return true; }}")
edit(T+"injective.rs", ("Surface::Spheroid { frame, radii } => poles(&frame, radii.polar_radius()),",
  f"Surface::Spheroid {{ .. }} if {M('t3')} => Some(Vec::new()),\n        Surface::Spheroid {{ frame, radii }} if {M('t4')} => poles(&frame, radii.equatorial_radius()),\n        Surface::Spheroid {{ frame, radii }} => poles(&frame, radii.polar_radius()),"))
head(T+"injective.rs", r"fn chart_regular\([^{]*\{", f"if {M('t5')} && {SPH} {{ return true; }}")
head(T+"pcurves/mint.rs", r"pub\(super\) fn polar_arm_inf<[^{]*\{", f"if {M('t6')} && {SPH} {{ return polar_arm(surface); }}")
edit(T+"chart.rs", ("ChartKind::Spheroid => None,\n            ChartKind::Torus { minor", f"ChartKind::Spheroid => {M('t7')}.then(T::one),\n            ChartKind::Torus {{ minor"))
head(G+"pcurve_cache.rs", r"fn incidence_chart<[^{]*\{", f"if {M('g1')} {{ return Ok(()); }}")
edit(G+"pcurve_cache.rs",
 ("SupSpeed::new(radii.equatorial_radius().max(radii.polar_radius())),", f"SupSpeed::new(if {M('g2')} {{ radii.equatorial_radius() }} else {{ radii.equatorial_radius().max(radii.polar_radius()) }}),"),
 ("Surface::Spheroid { radii, .. } => radii.equatorial_radius(),", f"Surface::Spheroid {{ radii, .. }} => if {M('g3')} {{ radii.polar_radius() }} else {{ radii.equatorial_radius() }},"),
 ("Surface::Sphere { .. } | Surface::Spheroid { .. } => {\n            let half_turn", f"Surface::Spheroid {{ .. }} if {M('g4')} => azimuth_lever(surface, T::zero()),\n        Surface::Sphere {{ .. }} | Surface::Spheroid {{ .. }} => {{\n            let half_turn"),
 ("d_axis * radii.polar_radius(),", f"d_axis * if {M('g5')} {{ radii.equatorial_radius() }} else {{ radii.polar_radius() }},"))
head(G+"props/curved.rs", r"pub fn closed_surface<[^{]*\{", f"if {M('g6')} && {SPH} {{ return Ok(None); }}")
head(G+"implicit.rs", r"pub fn min_radius_of_curvature<[^{]*\{", f"if {M('g7')} && let Surface::Spheroid {{ radii, .. }} = s {{ return radii.equatorial_radius(); }}")
head(T+"props/quad_lane.rs", r"pub\(super\) fn translated_surface<[^{]*\{", f"if {M('t8')} && {SPH} {{ return None; }}")
