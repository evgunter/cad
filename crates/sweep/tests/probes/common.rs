use core::f64::consts::PI;
pub use geom_core::test_support::RawEnds as _;
pub use geom_core::{Affine3, Angle, Band, Interval, Point2, Point3, Tol, UnitVec3, Vec3};
pub use sweep::test_support::{extruded, finished, revolved_about_y_at, sketch_from_axes};
pub use topo::{Body, Draft, DraftError, EdgeKey, FaceKey, NeutralPlane, draft_faces};
pub(crate) use crate::draft_plane_walls::{Done, Lane, at_rest, keys, less, normal_of, tol, DEG};

pub type Loop = Vec<(f64, f64, f64)>;

/// Signed distance to the region left of the loop, positive on the left.
pub(crate) fn sdf(l: &Loop, p: (f64, f64)) -> f64 {
    let n = l.len();
    let (mut best, mut wind) = (f64::INFINITY, 0.0);
    let ang = |a: (f64, f64), b: (f64, f64)| {
        let (ax, ay, bx, by) = (a.0 - p.0, a.1 - p.1, b.0 - p.0, b.1 - p.1);
        (ax * by - ay * bx).atan2(ax * bx + ay * by)
    };
    for i in 0..n {
        let (x0, y0, b) = l[i];
        let (x1, y1, _) = l[(i + 1) % n];
        if b == 0.0 {
            let (dx, dy) = (x1 - x0, y1 - y0);
            let t = (((p.0 - x0) * dx + (p.1 - y0) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            best = best.min((p.0 - x0 - t * dx).hypot(p.1 - y0 - t * dy));
            wind += ang((x0, y0), (x1, y1));
        } else {
            let (c, r, a0, sweep) = arc(l[i], l[(i + 1) % n]);
            let m = 200;
            let at = |j: usize| {
                let a = a0 + sweep * j as f64 / m as f64;
                (c.0 + r * a.cos(), c.1 + r * a.sin())
            };
            for j in 0..m { wind += ang(at(j), at(j + 1)); }
            let a = (p.1 - c.1).atan2(p.0 - c.0);
            let mut rel = (a - a0) * sweep.signum();
            rel = rel.rem_euclid(2.0 * PI);
            if rel <= sweep.abs() { best = best.min(((p.0 - c.0).hypot(p.1 - c.1) - r).abs()); }
            for q in [at(0), at(m)] { best = best.min((p.0 - q.0).hypot(p.1 - q.1)); }
        }
    }
    if wind > PI { best } else { -best }
}

/// Centre, radius, start angle, signed sweep.
pub(crate) fn arc(a: (f64, f64, f64), z: (f64, f64, f64)) -> ((f64, f64), f64, f64, f64) {
    let (dx, dy) = (z.0 - a.0, z.1 - a.1);
    let ch = dx.hypot(dy);
    let sweep = 4.0 * a.2.atan();
    let r = ch / (2.0 * (sweep / 2.0).sin()).abs();
    // Centre: left of the chord for b in (0,1).
    let h = ch / 2.0 * (1.0 - a.2 * a.2) / (2.0 * a.2);
    let c = ((a.0 + z.0) / 2.0 - dy / ch * h, (a.1 + z.1) / 2.0 + dx / ch * h);
    (c, r, (a.1 - c.1).atan2(a.0 - c.0), sweep)
}

pub(crate) fn area_perimeter(l: &Loop) -> (f64, f64, f64) {
    let (mut a, mut p, mut turn) = (0.0, 0.0, 0.0);
    for i in 0..l.len() {
        let (u, v) = (l[i], l[(i + 1) % l.len()]);
        a += (u.0 * v.1 - u.1 * v.0) / 2.0;
        if u.2 == 0.0 { p += (v.0 - u.0).hypot(v.1 - u.1) } else {
            let (_, r, _, s) = arc(u, v);
            a += r * r / 2.0 * (s - s.sin());
            p += r * s.abs();
            turn += s / 2.0;
        }
    }
    (a, p, turn)
}

/// A polygon with every corner rounded by its radius.
pub(crate) fn round_corners(pts: &[(f64, f64)], radii: &[f64]) -> Loop {
    let n = pts.len();
    let mut out = Vec::new();
    for i in 0..n {
        let (a, b, c) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
        let (u, v) = ((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1));
        let (lu, lv) = (u.0.hypot(u.1), v.0.hypot(v.1));
        let th = (u.0 * v.1 - u.1 * v.0).atan2(u.0 * v.0 + u.1 * v.1);
        let t = radii[i] * (th / 2.0).tan().abs();
        out.push((b.0 - u.0 / lu * t, b.1 - u.1 / lu * t, (th / 4.0).tan()));
        out.push((b.0 + v.0 / lv * t, b.1 + v.1 / lv * t, 0.0));
    }
    // Drop straights with no length.
    let m = out.len();
    (0..m).filter(|&i| {
        let (p, q) = (out[i], out[(i + 1) % m]);
        p.2 != 0.0 || (p.0 - q.0).hypot(p.1 - q.1) > 1e-12
    }).map(|i| out[i]).collect()
}

pub(crate) fn prism<T: Lane>(loops: &[Loop], z: (f64, f64)) -> Body<T> {
    let v = |x, y, z| Vec3::new(x, y, z).map(T::from_f64);
    let loops = loops.iter().map(|pts| profile::test_support::bulge_loop(
        pts.iter().map(|&(x, y, b)| (Point2::new(T::from_f64(x), T::from_f64(y)), T::from_f64(b))).collect()));
    extruded(
        sketch_from_axes(Point3::new(0.0, 0.0, z.0).map(T::from_f64), v(1., 0., 0.), v(0., 1., 0.), tol()),
        loops.collect(), T::from_f64(z.1 - z.0), tol())
}

#[derive(Clone, Copy, Debug)]
pub struct Pose { pub axis: [f64; 3], pub angle: f64, pub shift: [f64; 3] }
impl Pose {
    pub const HOME: Pose = Pose { axis: [0., 0., 1.], angle: 0.0, shift: [0.; 3] };
    pub(crate) fn map<T: Lane>(&self) -> [Affine3<T>; 2] {
        let v = |a: [f64; 3]| Vec3::new(a[0], a[1], a[2]).map(T::from_f64);
        let o = Point3::new(T::zero(), T::zero(), T::zero());
        [Affine3::rotation_about_axis(o, v(self.axis), T::from_f64(self.angle)), Affine3::translation(v(self.shift))]
    }
    pub(crate) fn body<T: Lane>(&self, b: Body<T>) -> Body<T> {
        if self.angle == 0.0 && self.shift == [0.; 3] { return b; }
        self.map::<T>().iter().fold(b, |b, m| topo::transform_rigid(&b, &geom_core::test_support::rigid(m, tol())).unwrap())
    }
    pub(crate) fn point<T: Lane>(&self, p: Point3<T>) -> Point3<T> { self.map::<T>().iter().fold(p, |p, m| m.transform_point(p)) }
    pub(crate) fn draft<T: Lane>(&self, z0: f64, angle: f64) -> Draft<T> {
        let home = crate::draft_plane_walls::from_level::<T>(z0, angle);
        if self.angle == 0.0 && self.shift == [0.; 3] { return home; }
        let up = UnitVec3::squared(self.map::<T>()[0].transform_vec(home.pull.get()));
        Draft { pull: up, neutral: NeutralPlane { origin: self.point(home.neutral.origin), normal: up }, angle: home.angle }
    }
}

pub(crate) fn volume<T: Lane>(body: &Done<T>) -> Result<(f64, f64), String> {
    let v = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol())).map_err(|e| format!("{e:?}"))?.enclosure.volume_bracket();
    Ok((v.lo(), v.hi()))
}

pub(crate) fn stands(body: &Body<f64>, p: Point3<f64>) -> Option<bool> {
    let band = Band::linear(tol()).unwrap();
    match topo::point_in_solid(body, p, band, tol()) {
        Ok(topo::SolidContainment::In) => Some(true),
        Ok(topo::SolidContainment::Out) => Some(false),
        _ => None,
    }
}

/// Every edge's carrier is on both its faces, ends at its vertices.
pub(crate) fn edges_lie(body: &Body<f64>, eps: f64) -> Result<(), String> {
    for (e, rec) in body.edges() {
        let c = body.get_curve_geom(rec.curve).unwrap().certified().unwrap();
        let (a, b) = c.params();
        for f in topo::edge_faces(body, e) {
            let s = body.face_surface(f).unwrap();
            for j in 0..=8 {
                let p = c.carrier().eval(a + (b - a) * j as f64 / 8.0);
                let off = off_surface(s, p);
                if off > eps { return Err(format!("{e:?} on {f:?} ({:?}) off by {off:e}", s.kind())); }
            }
        }
    }
    Ok(())
}
pub(crate) fn off_surface(s: &geom::Surface<f64>, p: Point3<f64>) -> f64 {
    match s {
        geom::Surface::Plane { frame } => (p - frame.origin()).dot(frame.axis()).abs(),
        geom::Surface::Cylinder { frame, radius } => { let d = p - frame.origin(); let h = d.dot(frame.axis()); ((d - frame.axis() * h).norm() - radius.get()).abs() }
        geom::Surface::Cone { frame, slope } => { let d = p - frame.origin(); let h = d.dot(frame.axis()); let r = (d - frame.axis() * h).norm(); let t = slope.get(); (r - h * t).abs() / (1.0 + t * t).sqrt() }
        _ => 0.0,
    }
}
pub(crate) fn faces_of_kind<T: Lane>(body: &Body<T>, kind: geom::SurfaceKind) -> Vec<FaceKey> {
    body.faces().map(|(f, _)| f).filter(|&f| body.face_surface(f).unwrap().kind() == kind).collect()
}
pub(crate) fn snapshot<T: Lane>(b: &Body<T>) -> String {
    let mut s = String::new();
    for (v, p) in b.vertex_points() { s += &format!("{v:?}{p:?}"); }
    for (f, _) in b.faces() { s += &format!("{f:?}{:?}", b.face_surface(f).unwrap()); }
    for (e, r) in b.edges() { s += &format!("{e:?}{:?}", b.get_curve_geom(r.curve).unwrap().certified().unwrap().params()); }
    s
}
/// `∫ f` by Simpson.
pub(crate) fn integral(a: f64, b: f64, n: usize, f: impl Fn(f64) -> f64) -> f64 {
    let h = (b - a) / n as f64;
    (0..n).map(|i| { let x = a + h * i as f64; h / 6.0 * (f(x) + 4.0 * f(x + h / 2.0) + f(x + h)) }).sum()
}
