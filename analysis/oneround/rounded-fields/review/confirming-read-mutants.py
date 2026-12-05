import sys
root=sys.argv[1]
def sub(path, old, new):
    p=root+"/"+path; s=open(p).read()
    assert s.count(old)==1, (path, old[:50], s.count(old))
    open(p,"w").write(s.replace(old,new))
M="geom_core::running::review_mutant"
R="crates/geom-core/src/running.rs"
sub(R,"/// The unit roundoff of `f64`",'''#[doc(hidden)]
#[must_use]
pub fn review_mutant(name: &str) -> bool {
    static M: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    M.get_or_init(|| std::env::var("REVIEW_MUTANT").unwrap_or_default()) == name
}

/// The unit roundoff of `f64`''')
sub(R,"            value: -self.value,\n","            value: if review_mutant(\"z1\") { T::zero() - self.value } else { -self.value },\n")
sub(R,"            error: two * self.error,","            error: if review_mutant(\"z6a\") { self.error } else if review_mutant(\"z6b\") { two * self.error + T::from_f64(UNIT_ROUNDOFF) * (two * self.value).abs() } else { two * self.error },")
sub(R,"""            drift = box_drift([held, point.map(|c| c.shadow)]);
        }
        Some(euclidean(drift))""","""            drift = box_drift([held, point.map(|c| c.shadow)]);
            if review_mutant("m1") { drift = point.map(|c| c.shadow.error); }
            if review_mutant("m2") { for d in &mut drift { if d.is_nan() { *d = 0.0; } } }
        }
        if review_mutant("m3") { return Some(drift.iter().fold(0.0f64, |a, &b| if b.is_nan() { f64::NAN } else { a.max(b) })); }
        if review_mutant("m4") { let mut d = drift; d[1] = 0.0; return Some(euclidean(d)); }
        if review_mutant("m5") { let mut d = drift; d[2 % N] = 0.0; return Some(euclidean(d)); }
        Some(euclidean(drift))""")
G="crates/geom-brep/src/"
sub(G+"roots.rs","Margin::of(read.lower_end()), band)?;","Margin::of(if %s(\"m6\") { read.value } else if %s(\"m7\") { read.upper_end() } else { read.lower_end() }), band)?;"%(M,M))
sub(G+"roots.rs","Margin::of(read.upper_end()), band)?;","Margin::of(if %s(\"m8\") { read.value } else { read.upper_end() }), band)?;"%M)
sub(G+"curve_face/pose.rs","        form: extreme,","        form: if %s(\"m9\") { Rounded::exact(extreme.value.abs() + extreme.error * T::from_f64(0.5)) } else { extreme },"%M)
sub(G+"implicit.rs","        phase_error: geom_core::running::summed_bound([e_u, e_v]),","        phase_error: if %s(\"m10\") { geom_core::running::summed_bound([e_v]) } else if %s(\"m11\") { geom_core::running::euclidean([e_u.error, e_v.error]) } else { geom_core::running::summed_bound([e_u, e_v]) },"%(M,M))
sub(G+"pcurve_cache.rs","        let error = geom_core::running::summed_bound(off);","        let error = if %s(\"m12\") { geom_core::running::summed_bound([off[0], off[1]]) } else if %s(\"m13\") { geom_core::running::euclidean([off[0].error, off[1].error, off[2].error]) } else { geom_core::running::summed_bound(off) };"%(M,M))
sub(G+"curve_face/circle_roots.rs","        geom_core::running::widest_bound([self.lo, self.hi])","        if %s(\"m14\") { return (self.lo.error + self.hi.error) * T::from_f64(0.5); }\n        geom_core::running::widest_bound([self.lo, self.hi])"%M)
sub(G+"curve_face/circle_roots.rs","weighted_bound([(hi_value / swing, lo), (lo_value / swing, hi)]);","weighted_bound(if %s(\"m15\") { [(hi_value / swing, hi), (lo_value / swing, lo)] } else { [(hi_value / swing, lo), (lo_value / swing, hi)] });"%M)
