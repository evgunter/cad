import sys, io
root = sys.argv[1]
def sub(path, old, new, count=1):
    p = root + '/' + path
    s = open(p).read()
    assert s.count(old) == count, (path, old, s.count(old))
    open(p, 'w').write(s.replace(old, new))

M = 'geom_core::review_mutant'
# 0. the switch
sub('crates/geom-core/src/lib.rs', 'extern crate self as geom_core;\n',
'''extern crate self as geom_core;

/// REVIEW (report branch only): whether the mutant `name` is on, by the
/// environment's `M8_MUTANT`. Off, every site reads as the frozen head does.
#[must_use]
#[allow(clippy::disallowed_methods)]
pub fn review_mutant(name: &str) -> bool {
    static ON: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    ON.get_or_init(|| std::env::var("M8_MUTANT").unwrap_or_default()) == name
}
''')
# 1. off_spheroid
sub('crates/geom/src/cover/carrier.rs',
'''    let ball = inward * least;
    let radius = least.powi(2) / greatest;''',
'''    let ball = inward * if geom_core::review_mutant("ball_greatest") { greatest } else { least };
    let radius = if geom_core::review_mutant("roll_least") { least } else { least.powi(2) / greatest };''')
sub('crates/geom/src/cover/carrier.rs',
'''    (T::zero() - inward / slope).max(ball).max(rolled)''',
'''    let outer = T::zero() - inward / slope;
    let outer = if geom_core::review_mutant("outer_squared") { outer * scale * scale } else { outer };
    let rolled = if geom_core::review_mutant("roll_no_second_order") { inward * (scale / slope) } else { rolled };
    outer.max(ball).max(rolled)''')
# expand
sub('crates/geom/src/surfaces/spheroid.rs',
'''        let Ok(size) = Size::new(self.least()) else {''',
'''        let Ok(size) = Size::new(if geom_core::review_mutant("expand") { self.greatest() } else { self.least() }) else {''')
sub('crates/topo/src/spheroid_region.rs',
'''        let least = radii.least();
        Self {
            frame,''',
'''        let least = if geom_core::review_mutant("expand") { radii.greatest() } else { radii.least() };
        Self {
            frame,''')
# 2. curvature
sub('crates/geom-brep/src/curvature_arm.rs',
'''    q.sqrt() * q.min(a2) / (a * c)''',
'''    if geom_core::review_mutant("arm_greater") { return q.sqrt() * q.max(a2) / (a * c); }
    q.sqrt() * q.min(a2) / (a * c)''')
sub('crates/geom-brep/src/curvature_arm.rs',
'''                Lever::curvature_radius(a.min(b)),
                Lever::curvature_radius(a.max(b)),''',
'''                Lever::curvature_radius(if geom_core::review_mutant("arms_both_max") { a.max(b) } else { a.min(b) }),
                Lever::curvature_radius(a.max(b)),''')
sub('crates/geom-brep/src/implicit.rs',
'''            radii.least().powi(2) / radii.greatest()
        }''',
'''            if geom_core::review_mutant("minrad_least") { return radii.least(); }
            radii.least().powi(2) / radii.greatest()
        }''')
sub('crates/geom-brep/src/implicit.rs',
'''            (d.dot(along) - T::from_f64(2.0) * d.dot(n) * along.dot(n)) / len''',
'''            if geom_core::review_mutant("hessian_first_term") { return d.dot(along) / len; }
            (d.dot(along) - T::from_f64(2.0) * d.dot(n) * along.dot(n)) / len''')
# 3. pcurves
sub('crates/geom-brep/src/pcurve_cache.rs',
'''    fn sine(self, h: T) -> T {
        h / self.polar''',
'''    fn sine(self, h: T) -> T {
        if geom_core::review_mutant("sine_equatorial") { return h / self.equatorial; }
        h / self.polar''')
sub('crates/geom-brep/src/pcurve_cache.rs',
'''                least: radii.least(),
                squash: Some(radii.equatorial_radius() / radii.polar_radius()),''',
'''                least: if geom_core::review_mutant("coax_lever_greatest") { radii.greatest() } else { radii.least() },
                squash: Some(radii.equatorial_radius() / radii.polar_radius()),''')
sub('crates/geom-brep/src/pcurve_cache.rs',
'''        Surface::Spheroid { frame, radii } => {
            crate::implicit::spheroid_distance_below(frame, radii, p)
        }''',
'''        Surface::Spheroid { frame, radii } => {
            if geom_core::review_mutant("chart_distance_zero") { return T::zero(); }
            crate::implicit::spheroid_distance_below(frame, radii, p)
        }''')
# 4. edge wedge turn
sub('crates/geom-brep/src/edge_wedge.rs',
'''            Some((length + T::pi() * slack) / radius)''',
'''            if geom_core::review_mutant("turn_no_slack") { return Some(length / crate::implicit::min_radius_of_curvature(surface, at)); }
            Some((length + T::pi() * slack) / radius)''')
# 5. contact gradient, composite divisor
sub('crates/geom-brep/src/contact.rs',
'''            bvec_plus(&w, &bvec_along(axis, &height.scaled(ratio.powi(2))))''',
'''            let ratio = if geom_core::review_mutant("contact_gradient_unsquared") { ratio.sqrt() } else { ratio };
            bvec_plus(&w, &bvec_along(axis, &height.scaled(ratio.powi(2))))''')
sub('crates/geom-brep/src/curve_face/composite/walk.rs',
'''            (s + equatorial) * T::one().max(squash)''',
'''            if geom_core::review_mutant("divisor_no_squash") { return_divisor_m8(s + equatorial) } else { (s + equatorial) * T::one().max(squash) }''')
# 6. topo
sub('crates/topo/src/face_normal.rs',
'''            let off = Margin::of(geom_brep::implicit_residual(surface, p));''',
'''            let off = Margin::of(if geom_core::review_mutant("normal_anywhere") { T::zero() } else { geom_brep::implicit_residual(surface, p) });''')
sub('crates/topo/src/cover.rs',
'''        Surface::Spheroid { radii, .. } => radii.least(),''',
'''        Surface::Spheroid { radii, .. } => if geom_core::review_mutant("cap_greatest") { radii.greatest() } else { radii.least() },''')
sub('crates/topo/src/cover.rs',
'''                u: Some(radii.least()),
                v: Some(radii.least()),''',
'''                u: Some(if geom_core::review_mutant("channels_greatest") { radii.greatest() } else { radii.least() }),
                v: Some(if geom_core::review_mutant("channels_greatest") { radii.greatest() } else { radii.least() }),''')
sub('crates/topo/src/cover.rs',
'''                let point = off * (a * (a / reach)) + axis * (c * (c * up / reach));''',
'''                let point = if geom_core::review_mutant("crest_of_a_sphere") { e * a.max(c) } else { off * (a * (a / reach)) + axis * (c * (c * up / reach)) };''')
sub('crates/topo/src/injective.rs',
'''    if !matches!(surface, Surface::Sphere { .. } | Surface::Spheroid { .. })
        || !(u.0 <= u.1 && v.0 <= v.1)''',
'''    if !matches!(surface, Surface::Sphere { .. } | Surface::Spheroid { .. })
        || (geom_core::review_mutant("no_pole_slivers") && matches!(surface, Surface::Spheroid { .. }))
        || !(u.0 <= u.1 && v.0 <= v.1)''')
sub('crates/topo/src/chart_region.rs',
'''                    (radii.equatorial_radius(), radii.least(), "spheroid")''',
'''                    (radii.equatorial_radius(), if geom_core::review_mutant("arm_along_greatest") { radii.greatest() } else { radii.least() }, "spheroid")''')
sub('crates/topo/src/clearance.rs',
'''                    Surface::Spheroid { radii, .. } => outset * (radii.greatest() / radii.least()),''',
'''                    Surface::Spheroid { radii, .. } if !geom_core::review_mutant("outset_unscaled") => outset * (radii.greatest() / radii.least()),''')
sub('crates/topo/src/clearance.rs',
'''        Surface::Spheroid { radii, .. } => radii.greatest(),
        _ => return false,''',
'''        Surface::Spheroid { radii, .. } => if geom_core::review_mutant("one_sphere_least") { radii.least() } else { radii.greatest() },
        _ => return false,''')
sub('crates/topo/src/contain.rs',
'''            let elevation = geom_brep::implicit_residual(surface, q);
            ruled_face_containment(body, face, elevation, q, band, asked)''',
'''            let elevation = if geom_core::review_mutant("contain_on_anywhere") { T::zero() } else { geom_brep::implicit_residual(surface, q) };
            ruled_face_containment(body, face, elevation, q, band, asked)''')
