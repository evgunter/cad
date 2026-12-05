import sys
root=sys.argv[1]
def sub(path, old, new, count=1):
    p=root+"/"+path; s=open(p).read()
    assert s.count(old)==count, (path, old[:50], s.count(old))
    open(p,"w").write(s.replace(old,new))
M="geom_core::running::review_mutant"
# switch
sub("crates/geom-core/src/running.rs","/// The unit roundoff of `f64`",
'''/// Review-only mutant switch (REVIEW_MUTANT env).
#[doc(hidden)]
#[must_use]
pub fn review_mutant(name: &str) -> bool {
    static M: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    M.get_or_init(|| std::env::var("REVIEW_MUTANT").unwrap_or_default()) == name
}

/// The unit roundoff of `f64`''')
# door mutants
sub("crates/geom-core/src/running.rs","""        let error = factor.abs() * self.error;
        if power_of_two(k.get()) {
            Self { value, error }""","""        let error = factor.abs() * self.error;
        if review_mutant("d1") { return Self { value, error }; }
        if power_of_two(k.get()) {
            if review_mutant("d6") { return Self { value, error: self.error }; }
            Self { value, error }""")
sub("crates/geom-core/src/running.rs","""        .fold(T::zero(), |sum, (k, r)| sum + k.abs() * r.error)""","""        .fold(T::zero(), |sum, (k, r)| sum + if review_mutant("d2") { k } else { k.abs() } * r.error)""")
sub("crates/geom-core/src/running.rs","""        core::array::from_fn(|c| widest[c].max(p[c].error))""","""        core::array::from_fn(|c| if review_mutant("d3") { widest[c] + p[c].error } else if review_mutant("d8") { widest[c].max(p[0].error) } else { widest[c].max(p[c].error) })""")
sub("crates/geom-core/src/running.rs","""    values.into_iter().fold(T::zero(), |sum, r| sum + r.error)""","""    values.into_iter().fold(T::zero(), |sum, r| if review_mutant("d4") { sum.max(r.error) } else { sum + r.error })""")
sub("crates/geom-core/src/running.rs","""            value: self.value.abs(),
            error: self.error,""","""            value: self.value.abs(),
            error: if review_mutant("d5") { T::zero() } else { self.error },""")
sub("crates/geom-core/src/running.rs","""        box_drift(points.into_iter().map(|p| p.map(|c| c.shadow)))""","""        if review_mutant("d7") { return box_drift(points.into_iter().take(1).map(|p| p.map(|c| c.shadow))); }
        box_drift(points.into_iter().map(|p| p.map(|c| c.shadow)))""")
# site mutants
sub("crates/geom-brep/src/curve_face/circle_roots.rs","""    let at_root =
        geom_core::running::weighted_bound([(hi_value / swing, lo), (lo_value / swing, hi)]);""",
"""    let at_root = if %s("s1") {
        geom_core::running::weighted_bound([(lo_value / swing, lo), (hi_value / swing, hi)])
    } else if %s("s2") {
        T::zero()
    } else if %s("s3") {
        geom_core::running::weighted_bound([(hi_value / swing, lo)])
    } else if %s("s3b") {
        geom_core::running::weighted_bound([(lo_value / swing, hi)])
    } else {
        geom_core::running::weighted_bound([(hi_value / swing, lo), (lo_value / swing, hi)])
    };""" % (M,M,M,M))
sub("crates/geom-brep/src/curve_face/circle_roots.rs","""        geom_core::running::widest_bound([self.lo, self.hi])""","""        if %s("s4") { return geom_core::running::widest_bound([self.lo]); }
        if %s("s4b") { return geom_core::running::widest_bound([self.hi]); }
        if %s("s5") { return T::zero(); }
        geom_core::running::widest_bound([self.lo, self.hi])""" % (M,M,M))
sub("crates/geom-brep/src/implicit.rs","""        phase_error: geom_core::running::summed_bound([e_u, e_v]),""","""        phase_error: if %s("s6") { geom_core::running::widest_bound([e_u, e_v]) } else if %s("s7") { T::zero() } else { geom_core::running::summed_bound([e_u, e_v]) },""" % (M,M))
sub("crates/geom-brep/src/pcurve_cache.rs","""        let error = geom_core::running::summed_bound(off);""","""        let error = if %s("s8") { geom_core::running::widest_bound(off) } else if %s("s9") { T::zero() } else { geom_core::running::summed_bound(off) };""" % (M,M))
sub("crates/geom/src/curves/conic.rs","""    let doubled = transcendental(sh).square().scaled(geom_core::lit!(2.0));""","""    let doubled = transcendental(sh).square().scaled(geom_core::lit!(2.0));
    let doubled = if %s("s10") { Rounded::exact(doubled.value) } else if %s("s11") { Rounded { value: doubled.value, error: transcendental(sh).square().error } } else { doubled };""" % (M,M))
sub("crates/geom/src/curves/conic.rs","""    (-first, transcendental(s) - Rounded::exact(s0))""","""    if %s("s12") { return (Rounded::exact((-first).value), transcendental(s) - Rounded::exact(s0)); }
    (-first, transcendental(s) - Rounded::exact(s0))""" % M)
sub("crates/geom-brep/src/implicit.rs","""    rho * cos_a - h.abs() * sin_a""","""    if %s("s13") { return rho * cos_a - Rounded::exact(h.value.abs()) * sin_a; }
    rho * cos_a - h.abs() * sin_a""" % M)
sub("crates/geom-brep/src/curve_face/pose.rs","""            form: extreme,""","""            form: if %s("s14") { Rounded::exact(extreme.value) } else { extreme },""" % M)
sub("crates/topo/src/spline_trim.rs","""        let mut worst = [du, dv];""","""        let mut worst = if %s("s15") { [dv, du] } else if %s("s16") { [du, 0.0] } else { [du, dv] };""" % (M,M))
sub("crates/topo/src/spline_trim.rs","""        let cut = euclidean([x, y, z]);""","""        let cut = if %s("s17") { x.max(y).max(z) } else if %s("s17b") { x } else { euclidean([x, y, z]) };""" % (M,M))
sub("crates/geom-brep/src/pcurve_cache/spline_incidence.rs","""    geom_core::running::euclidean([x, y, z])""","""    if %s("s18") { return x.max(y).max(z); }
    if %s("s18b") { return x; }
    if %s("s18c") { return [x, y, z].into_iter().fold(0.0f64, |a, b| if b.is_nan() { a } else { a.max(b) }); }
    geom_core::running::euclidean([x, y, z])""" % (M,M,M))
