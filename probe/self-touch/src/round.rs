//! Curved faces that touch themselves (`bin/curved.rs`'s families).
use crate::{Rng, tol};
use geom_core::Point2;
use sweep::{Revolution, test_support as st};
use topo::{AtRestBody, BooleanResult};
pub type B = AtRestBody<f64>;
fn d(a: f64) -> (f64, f64) { let a = a.to_radians(); (a.cos(), a.sin()) }
/// A corner at the origin from tangent angle `lo` to `hi` (degrees), its two
/// edges turning by `t` degrees each (0 a line), out to `r`.
fn sector((lo, hi): (f64, f64), (t0, t1): (f64, f64), r: f64) -> Vec<(Point2<f64>, f64)> {
    let (c0, c1) = (lo + t0 / 2., hi - t1 / 2.);
    let b = |t: f64| (t.to_radians() / 4.).tan();
    let p = |a: f64, r: f64| { let (x, y) = d(a); Point2::new(r * x, r * y) };
    let mut v = vec![(Point2::new(0., 0.), b(t0)), (p(c0, r), 0.)];
    let n = ((c1 - c0) / 80.).floor() as usize;
    for k in 1..=n { v.push((p(c0 + (c1 - c0) * k as f64 / (n + 1) as f64, r * 1.1), 0.)); }
    v.push((p(c1, r), b(t1)));
    v
}
fn put(v: Vec<(Point2<f64>, f64)>, z: (f64, f64)) -> B { st::at_rest(&st::prism_at(v, z.0, z.1 - z.0, tol()), tol()) }
pub fn vol(b: &B) -> f64 { measured(b) }
std::thread_local! {
    /// How near two volumes have to be: `1e-7`, or a quadrature's.
    pub static NEAR: std::cell::Cell<f64> = const { std::cell::Cell::new(1e-7) };
}
/// The volume, by the closed forms or, where a face has none, by quadrature.
pub fn measured<F: topo::FinishedBody<Scalar = f64>>(b: &F) -> f64 {
    if let Ok(m) = topo::mass_properties_structural(b, tol()) { return m.volume; }
    topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol())).map_or(f64::NAN, |m| {
        NEAR.with(|n| n.set(n.get() + m.enclosure.volume_pad.abs()));
        m.enclosure.volume
    })
}
#[track_caller]
pub fn bod(r: Result<BooleanResult<f64>, topo::BooleanError>) -> Option<Option<B>> {
    match r { Ok(BooleanResult::Body(r)) => Some(Some(r.body)), Ok(BooleanResult::Empty) => Some(None), Err(e) => { if std::env::var("WHY").is_ok() { eprintln!("{} {}", std::panic::Location::caller().line(), format!("{e:?}").chars().take(300).collect::<String>()); } None } }
}
/// `a`, `b`, and the parts of `a` that its volume and overlaps are summed by.
pub fn case(fam: &str, seed: u64) -> Option<(B, B, Vec<B>, String)> {
    let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xABCD);
    let turn = |r: &mut Rng| [0., 0., 30., 60., -30., -60.][r.below(6) as usize];
    let mut r2 = Rng(seed ^ 0x77);
    let mut draw = |step: f64, rad: f64| {
        let lo = step * r2.int(0, (360. / step) as i64 - 1);
        let w = step * r2.int(1, (270. / step) as i64);
        let t = (turn(&mut r2), turn(&mut r2));
        (sector((lo, lo + w), t, rad), format!("({lo},{},{t:?})", lo + w))
    };
    match fam {
        "layer" => {
            let ((l, sl), (u, su), (s, ss)) = (draw(45., 1.), draw(45., 0.8), draw(45., 0.6));
            let z = [(0.4, 1.6), (1., 1.6), (0.4, 1.)][r.below(3) as usize];
            let (l, u) = (put(l, (0., 1.)), put(u, (1., 2.)));
            let a = bod(topo::union(&l, &u, tol()))??;
            Some((a, put(s, z), vec![l, u], format!("{sl} {su} {ss} {z:?}")))
        }
        "wall" => {
            // The wall's section, from (r0, -1) to (r1, 1), through (1, 0).
            let (kind, bulge) = [("cyl", 0.), ("cone", 0.), ("sphere", 0.), ("torus", 0.3)][r.below(4) as usize];
            let (q0, q1, bulge) = match kind {
                "cone" => ((1.3, -1.), (0.7, 1.), 0.),
                "sphere" => { let h = 0.6f64; ((0.8, -h), (0.8, h), (h.asin() / 2.).tan()) }
                "torus" => ((0.8, -0.6), (0.8, 0.6), bulge),
                _ => ((1., -1.), (1., 1.), 0.),
            };
            let p = |(x, y): (f64, f64)| Point2::new(x, y);
            let full = st::revolved_about_y(vec![(p((0.3, q0.1)), 0.), (p(q0), bulge), (p(q1), 0.), (p((0.3, q1.1)), 0.)], Revolution::Full, tol());
            let full = st::at_rest(&full, tol());
            let rect = |x: (f64, f64), y: (f64, f64), w: f64| {
                let v = vec![(p((x.0, y.0)), 0.), (p((x.1, y.0)), 0.), (p((x.1, y.1)), 0.), (p((x.0, y.1)), 0.)];
                st::at_rest(&st::revolved_about_y(v, Revolution::Partial(w), tol()), tol())
            };
            let core = bod(topo::subtract(&full, &rect((0.5, 1.6), (0., 0.4), 0.6), tol()))??;
            let ring = rect((0.5, 1.5), (-0.4, 0.), -0.6);
            let pad = bod(topo::subtract(&ring, &full, tol()))??;
            let a = bod(topo::union(&core, &pad, tol()))??;
            let y = [(0., 0.3), (-0.3, 0.), (-0.2, 0.2)][r.below(3) as usize];
            let x = [(0.8, 1.2), (0.6, 1.3)][r.below(2) as usize];
            let w = [0.3, -0.3][r.below(2) as usize];
            let mut b = rect(x, y, w);
            let cut = r.below(3);
            if cut == 1 { b = bod(topo::subtract(&b, &full, tol()))??; }
            if cut == 2 { b = bod(topo::intersect(&b, &full, tol()))??; }
            Some((a, b, vec![core, pad], format!("{kind} {x:?} {y:?} {w} cut {cut}")))
        }
        // On a slab, a piece whose edge runs through the point, a line or an
        // arc, and one or two whose corners stand on that edge. The slab's top
        // passes the point once for each. In `horn` a corner's edge leaves
        // along the first piece's, bent otherwise.
        "through" | "horn" | "thrice" | "horns" | "along" => {
            let half = 0.9f64;
            let bend = [0., 0.3, -0.3][r.below(3) as usize];
            let theta = 2. * f64::asin(half * bend);
            let drop = if bend == 0. { 0. } else { (1. - (1. - (half * bend).powi(2)).sqrt()) / bend };
            let at = |x: f64, y: f64| Point2::new(x, y);
            // Material above y = 0 near the point, its edge bent up or down.
            let u1 = vec![(at(-half, -drop), -(theta / 4.).tan()), (at(half, -drop), 0.), (at(half, 1.2), 0.), (at(-half, 1.2), 0.)];
            let turn = |r: &mut Rng| [0., 30., 60., -30., -60.][r.below(5) as usize];
            let spans: Vec<(f64, f64)> = match fam {
                "horn" => vec![[(180., 270.), (270., 360.), (225., 360.), (180., 315.)][r.below(4) as usize]],
                "horns" => vec![(180., [225., 247.5][r.below(2) as usize]), ([292.5, 315.][r.below(2) as usize], 360.)],
                "along" => vec![[(180., 270.), (270., 360.), (225., 360.), (180., 315.), (225., 315.)][r.below(5) as usize]],
                "through" => vec![[(225., 270.), (270., 315.), (225., 315.)][r.below(3) as usize]],
                _ => vec![(202.5, 247.5), (292.5, 337.5)],
            };
            let mut what = format!("bend {bend}");
            let mut up = put(u1, (1., 2.));
            let mut parts = vec![up.clone()];
            for span in spans {
                let t = (turn(&mut r), turn(&mut r));
                what += &format!(" u ({},{},{t:?})", span.0, span.1);
                let u = put(sector(span, t, 0.5), (1., 2.));
                parts.push(u.clone());
                up = bod(topo::union(&up, &u, tol()))??;
            }
            let slab = put(vec![(at(-0.6, -0.15), 0.), (at(0.6, -0.15), 0.), (at(0.6, 0.6), 0.), (at(-0.6, 0.6), 0.)], (0., 1.));
            parts.push(slab.clone());
            let a = bod(topo::union(&up, &slab, tol()))??;
            let (mut bl, mut bw) = (45. * r.int(0, 7), 45. * r.int(1, 5));
            let fine = |r: &mut Rng| [0., 10., 20., -10., -20., 45., -45.][r.below(7) as usize];
            let bt = if fam == "along" { (fine(&mut r), fine(&mut r)) } else { (turn(&mut r), turn(&mut r)) };
            // One edge of `b` leaves along the first piece's own.
            if fam == "along" {
                let on = 180. * r.int(0, 1);
                bw = 45. * r.int(1, 4);
                bl = if r.below(2) == 0 { on } else { (on - bw).rem_euclid(360.) };
            }
            let b = sector((bl, bl + bw), bt, 0.45);
            let z = [(0.4, 1.6), (1., 1.6), (0.4, 1.)][r.below(3) as usize];
            Some((a, put(b, z), parts, format!("{what} b ({bl},{},{bt:?}) {z:?}", bl + bw)))
        }
        // A prism with a corner at the point, and a ball whose seam leaves along
        // one of the corner's edges. Nothing touches itself.
        "plain" => {
            use geom_core::Vec3;
            let w = [45., 90., 135., 225., 270., 315.][r.below(6) as usize];
            let a = put(sector((0., w), (0., 0.), 0.6), (1., 2.));
            let rad = [0.05, 0.12, 0.2][r.below(3) as usize];
            let by = (15. * r.int(0, 23)).to_radians();
            let b = st::ball_poled_z(rad, Vec3::new(0., 0., 0.), tol());
            let b = turn_body(&b, Vec3::new(0., 1., 0.), std::f64::consts::FRAC_PI_2);
            let b = topo::transform_rigid(&b, &geom_core::RigidMotion::translation(Vec3::new(0., 0., rad)).ok()?).ok()?;
            let b = turn_body(&b, Vec3::new(1., 0., 0.), by);
            let b = topo::transform_rigid(&b, &geom_core::RigidMotion::translation(Vec3::new(0., 0., 1.)).ok()?).ok()?;
            Some((a.clone(), st::at_rest(&b, tol()), vec![a], format!("w {w} rad {rad} by {}", by.to_degrees())))
        }
        // A slab under a block whose edge runs through the point and under two
        // corners that stand on it, leaning apart: three vertices of one face.
        "fan3" => {
            let at = |x: f64, y: f64| Point2::new(x, y);
            let half = 0.9f64;
            let bend = [0., 0., 0.3, -0.3][r.below(4) as usize];
            let theta = 2. * f64::asin(half * bend);
            let drop = if bend == 0. { 0. } else { (1. - (1. - (half * bend).powi(2)).sqrt()) / bend };
            let u1 = vec![(at(-half, -drop), -(theta / 4.).tan()), (at(half, -drop), 0.), (at(half, 1.2), 0.), (at(-half, 1.2), 0.)];
            let slab = vec![(at(-0.6, -0.15), 0.), (at(0.6, -0.15), 0.), (at(0.6, 0.6), 0.), (at(-0.6, 0.6), 0.)];
            let mut parts = vec![put(u1, (1., 2.)), put(slab, (0., 1.))];
            let w = [[(195., 225.), (285., 330.)], [(210., 240.), (300., 345.)], [(202.5, 247.5), (292.5, 337.5)]][r.below(3) as usize];
            for (k, span) in w.into_iter().enumerate() {
                let x = if k == 0 { -1.5 } else { 1.5 };
                parts.push(crate::Piece { profile: sector(span, (0., 0.), 0.4).iter().map(|(p, _)| (4. * p.x, 4. * p.y)).collect(), o: [0., 0., 4.], e: [[1., 0., 0.], [0., 1., 0.], [x, -1.5, 2.]] }.body());
            }
            let mut a = parts[1].clone();
            for k in [0, 2, 3] { let Some(Some(u)) = bod(topo::union(&a, &parts[k], tol())) else { eprintln!("F3 no {k}"); return None }; a = u; }
            let (bl, bw) = (22.5 * r.int(0, 15), 45. * r.int(1, 5));
            let bt = (turn(&mut r), turn(&mut r));
            let z = [(0.4, 1.6), (1., 1.6), (0.4, 1.)][r.below(3) as usize];
            eprintln!("F3 built");
            Some((a, put(sector((bl, bl + bw), bt, 0.45), z), parts, format!("bend {bend} {w:?} b ({bl},{},{bt:?}) {z:?}", bl + bw)))
        }
        // A slab under a turned piece, whose round wall rises from the slab's top
        // along the edge through the point, and a leaning corner that stands on
        // the point; and a ball, or a prism, whose edge leaves along that edge.
        "ruled" => {
            use geom_core::Vec3;
            let at = |x: f64, y: f64| Point2::new(x, y);
            let (big, l) = (0.6f64, 0.5f64);
            let (kind, r0, r1, bulge) = [("cyl", big, big, 0.), ("cone", big + 0.15, big - 0.15, 0.),
                ("sphere", (big * big - l * l).sqrt(), (big * big - l * l).sqrt(), ((l / big).asin() / 2.).tan()), ("torus", big - 0.1, big - 0.1, 0.5)][(seed % 4) as usize];
            let l = if kind == "torus" { 0.2 } else { l };
            let turned = st::revolved_about_y(vec![(at(0.2, -l), 0.), (at(r0, -l), bulge), (at(r1, l), 0.), (at(0.2, l), 0.)], Revolution::Partial(-[0.8, 1.2][r.below(2) as usize]), tol());
            let up = Vec3::new(0., 0., 1.);
            let turned = turn_body(&turned, up, -std::f64::consts::FRAC_PI_2);
            let turned = st::at_rest(&topo::transform_rigid(&turned, &geom_core::RigidMotion::translation(Vec3::new(0., big, 1.)).ok()?).ok()?, tol());
            let span = [(225., 270.), (270., 315.), (225., 315.), (202.5, 247.5), (247.5, 337.5)][r.below(5) as usize];
            let lean = [0.5, 1.][r.below(2) as usize];
            let wedge = crate::Piece { profile: sector(span, (0., 0.), 0.4).iter().map(|(p, _)| (4. * p.x, 4. * p.y)).collect(), o: [0., 0., 4.], e: [[1., 0., 0.], [0., 1., 0.], [0., -2. * lean, 2.]] }.body();
            let slab = put(vec![(at(-0.6, -0.25), 0.), (at(0.6, -0.25), 0.), (at(0.6, 0.45), 0.), (at(-0.6, 0.45), 0.)], (0.5, 1.));
            let parts = vec![turned, wedge, slab];
            let Some(Some(a)) = bod(topo::union(&parts[0], &parts[2], tol())) else { eprintln!("R {kind} no slab"); return None };
            let Some(Some(a)) = bod(topo::union(&a, &parts[1], tol())) else { eprintln!("R {kind} no wedge"); return None };
            let rad = [0.05, 0.1, 0.2][r.below(3) as usize];
            let by = (15. * r.int(0, 23)).to_radians();
            let b = st::ball_poled_z(rad, Vec3::new(0., 0., 0.), tol());
            let b = turn_body(&b, Vec3::new(0., 1., 0.), std::f64::consts::FRAC_PI_2);
            let mut b = turn_body(&b, Vec3::new(1., 0., 0.), by + std::f64::consts::FRAC_PI_2);
            let mut p = Vec3::new(0., (by + std::f64::consts::FRAC_PI_2).sin(), -(by + std::f64::consts::FRAC_PI_2).cos()) * rad;
            if kind == "cone" {
                let w = 0.3f64.atan();
                b = turn_body(&b, up, w);
                p = p * w.cos() + up.cross(p) * w.sin() + up * (up.dot(p) * (1. - w.cos()));
            }
            let b = topo::transform_rigid(&b, &geom_core::RigidMotion::translation(up - p).ok()?).ok()?;
            eprintln!("R {kind} built");
            Some((a, st::at_rest(&b, tol()), parts, format!("{kind} span {span:?} lean {lean} rad {rad} by {}", by.to_degrees())))
        }
        // The least document's solid, and a ball whose seam leaves the point
        // along x both ways, its centre `15° * seed` about x from y.
        "axis" => {
            use geom_core::Vec3;
            let s = crate::touching(6., 3.);
            let parts: Vec<B> = s.0.iter().map(|q| q.body()).collect();
            let a = s.body()?;
            let rad = [0.05, 0.1, 0.2][(seed / 24 % 3) as usize];
            let by = (15. * (seed % 24) as f64).to_radians();
            let b = st::ball_poled_z(rad, Vec3::new(0., 0., 0.), tol());
            // The seam's middle is at (rad, 0, 0), then at (0, 0, -rad), then about x.
            let b = turn_body(&b, Vec3::new(0., 1., 0.), std::f64::consts::FRAC_PI_2);
            let b = turn_body(&b, Vec3::new(1., 0., 0.), by + std::f64::consts::FRAC_PI_2);
            let p = Vec3::new(0., (by + std::f64::consts::FRAC_PI_2).sin(), -(by + std::f64::consts::FRAC_PI_2).cos()) * rad;
            let b = topo::transform_rigid(&b, &geom_core::RigidMotion::translation(Vec3::new(1., 1.25, 0.75) - p).ok()?).ok()?;
            Some((a, st::at_rest(&b, tol()), parts, format!("rad {rad} by {}", 15 * (seed % 24))))
        }
        // A body that touches itself, of another family, and a turned prism with
        // an edge, a line or an arc, tangent there to an edge of it.
        "hug" => {
            use geom_core::Vec3;
            let base = ["through", "thrice", "wall", "wall2", "wall", "wall2"][r.below(6) as usize];
            let Some((a, _, parts, what)) = case(base, seed) else { eprintln!("H {base} base"); return None };
            let at: Vec<_> = a.vertices().map(|(k, v)| (k, *a.get_point(v.point).unwrap())).collect();
            let Some(&(_, p)) = at.iter().find(|(k, p)| at.iter().any(|(j, q)| j != k && (*q - *p).norm() < 1e-8)) else { eprintln!("H {base} touches at no two vertices"); return None };
            let mut leave = Vec::new();
            for (k, _) in a.edges() {
                let Some(c) = a.edge(k).unwrap().certified() else { eprintln!("H {base} uncertified"); return None };
                let (t0, t1) = c.params();
                for (t, s) in [(t0, 1.), (t1, -1.)] {
                    if (c.carrier().eval(t) - p).norm() < 1e-8 { leave.push(c.carrier().deriv(t).normalize() * s); }
                }
            }
            if leave.is_empty() { eprintln!("H {base} none leave"); return None; }
            let t = leave[r.below(leave.len() as u64) as usize];
            let w = 45. * r.int(1, 5);
            let bends = ([30., -30., 60., -60., 0.][r.below(5) as usize], turn(&mut r));
            let z = [(0., 0.3), (-0.3, 0.3), (-0.3, 0.)][r.below(3) as usize];
            // The first edge's tangent at the corner is along x.
            let mut b = put(sector((0., w), bends, 0.3), z).into_body();
            let x = Vec3::new(1., 0., 0.);
            let (axis, by) = if x.cross(t).norm() < 1e-9 { (Vec3::new(0., 0., 1.), if x.dot(t) > 0. { 0. } else { std::f64::consts::PI }) } else { (x.cross(t).normalize(), x.dot(t).clamp(-1., 1.).acos()) };
            if by != 0. { b = turn_body(&b, axis, by); }
            let roll = 15. * r.int(0, 23);
            if roll != 0. { b = turn_body(&b, t, roll.to_radians()); }
            let b = topo::transform_rigid(&b, &geom_core::RigidMotion::translation(Vec3::new(p.x, p.y, p.z)).ok()?).map_err(|e| eprintln!("H {base} moved {e:?}")).ok()?;
            eprintln!("H {base} built");
            Some((a, st::at_rest(&b, tol()), parts, format!("{base} [{what}] w {w} {bends:?} {z:?} roll {roll}")))
        }
        // `a` as in `through`, the second piece's edge at `k` of the tolerance
        // off the divider of the slab top's corner (straight down) at its end.
        "near" => {
            let at = |x: f64, y: f64| Point2::new(x, y);
            let half = 0.9f64;
            let bend = [0., 0., 0.3, -0.3][r.below(4) as usize];
            let theta = 2. * f64::asin(half * bend);
            let drop = if bend == 0. { 0. } else { (1. - (1. - (half * bend).powi(2)).sqrt()) / bend };
            let u1 = vec![(at(-half, -drop), -(theta / 4.).tan()), (at(half, -drop), 0.), (at(half, 1.2), 0.), (at(-half, 1.2), 0.)];
            let k = [0.3, 3., 30., -0.3, -3., -30.][(seed % 6) as usize];
            let off = (k * std::env::var("CAD_TOLERANCE_EPS").ok().and_then(|e| e.parse::<f64>().ok()).unwrap_or(1e-9) / 0.5).to_degrees();
            let turn = |r: &mut Rng| [0., 0., 30., -30.][r.below(4) as usize];
            let (tn, tf) = (if r.below(3) == 0 { turn(&mut r) } else { 0. }, turn(&mut r));
            let first = r.below(2) == 0;
            let (span, t) = if first { ((225., 270. + off), (tf, tn)) } else { ((270. + off, 315.), (tn, tf)) };
            let slab = vec![(at(-0.6, -0.15), 0.), (at(0.6, -0.15), 0.), (at(0.6, 0.6), 0.), (at(-0.6, 0.6), 0.)];
            let parts = vec![put(u1, (1., 2.)), put(sector(span, t, 0.5), (1., 2.)), put(slab, (0., 1.))];
            let a = bod(topo::union(&bod(topo::union(&parts[0], &parts[1], tol()))??, &parts[2], tol()))??;
            let (bl, bw) = (45. * r.int(0, 7), 45. * r.int(1, 5));
            let bt = (turn(&mut r), turn(&mut r));
            let z = [(0.4, 1.6), (1., 1.6), (0.4, 1.)][r.below(3) as usize];
            Some((a, put(sector((bl, bl + bw), bt, 0.45), z), parts, format!("k {k} bend {bend} first {first} {t:?} b ({bl},{},{bt:?}) {z:?}", bl + bw)))
        }
        // `a` as in `through`, and a round solid whose wall passes the point: a
        // rod, a cone or a ball, turned any way.
        "rod" => {
            let at = |x: f64, y: f64| Point2::new(x, y);
            let half = 0.9f64;
            let bend = [0., 0.3, -0.3][r.below(3) as usize];
            let theta = 2. * f64::asin(half * bend);
            let drop = if bend == 0. { 0. } else { (1. - (1. - (half * bend).powi(2)).sqrt()) / bend };
            let u1 = vec![(at(-half, -drop), -(theta / 4.).tan()), (at(half, -drop), 0.), (at(half, 1.2), 0.), (at(-half, 1.2), 0.)];
            let span = [(225., 270.), (270., 315.), (225., 315.), (202.5, 247.5), (247.5, 337.5)][r.below(5) as usize];
            let slab = vec![(at(-0.6, -0.15), 0.), (at(0.6, -0.15), 0.), (at(0.6, 0.6), 0.), (at(-0.6, 0.6), 0.)];
            let parts = vec![put(u1, (1., 2.)), put(sector(span, (0., 0.), 0.5), (1., 2.)), put(slab, (0., 1.))];
            let a = bod(topo::union(&bod(topo::union(&parts[0], &parts[1], tol()))??, &parts[2], tol()))??;
            use geom_core::Vec3;
            let rad = [0.12, 0.2, 0.3][r.below(3) as usize];
            let h = [0.3, 0.5][r.below(2) as usize];
            let kind = r.below(4);
            // Drawn about z, the wall through (rad, 0, 0).
            let long = [(-h, h), (0., h), (-0.7 * h, h)][r.below(3) as usize];
            let lean = if kind == 2 { [0.3, -0.3][r.below(2) as usize] } else { 0. };
            let body = if kind == 3 { st::ball_poled_z(rad, Vec3::new(0., 0., 0.), tol()) } else {
                let v = vec![(at(0., long.0), 0.), (at(rad + lean * long.0, long.0), 0.), (at(rad + lean * long.1, long.1), 0.), (at(0., long.1), 0.)];
                let b = st::revolved_about_y(v, Revolution::Full, tol());
                // y to z.
                turn_body(&b, Vec3::new(1., 0., 0.), std::f64::consts::FRAC_PI_2)
            };
            let fine = |r: &mut Rng| [0., 0., 0.25, 0.5, 0.75, 1., 1.25, 1.5, 1.75, 0.1, 0.4, 0.6, 1.1][r.below(13) as usize] * std::f64::consts::PI;
            let turns = [(Vec3::new(0., 0., 1.), fine(&mut r)), (Vec3::new(0., 1., 0.), [0., 0., 0.5, 0.25, -0.25, 0.15][r.below(6) as usize] * std::f64::consts::PI), (Vec3::new(0., 0., 1.), fine(&mut r))];
            let mut body = body;
            let mut p = Vec3::new(rad, 0., 0.);
            for (axis, by) in turns {
                body = turn_body(&body, axis, by);
                p = p * by.cos() + axis.cross(p) * by.sin() + axis * (axis.dot(p) * (1. - by.cos()));
            }
            let body = topo::transform_rigid(&body, &geom_core::RigidMotion::translation(Vec3::new(0., 0., 1.) - p).ok()?).ok()?;
            Some((a, st::at_rest(&body, tol()), parts, format!("rod kind {kind} rad {rad} long {long:?} lean {lean} bend {bend} span {span:?}")))
        }
        // A round wall with a pocket whose floor runs through the point, and a
        // pad outside whose corner stands under it.
        "wall2" => {
            let (kind, q0, q1, bulge) = match r.below(4) {
                0 | 1 => ("cyl", (1., -0.15), (1., 1.), 0.),
                2 => ("cone", (1.045, -0.15), (0.7, 1.), 0.),
                _ => { let (l, h) = (0.15f64, 0.6f64); ("sphere", ((1. - l * l).sqrt(), -l), (0.8, h), ((h.asin() + l.asin()) / 4.).tan()) }
            };
            let p = |(x, y): (f64, f64)| Point2::new(x, y);
            let full = st::revolved_about_y(vec![(p((0.3, q0.1)), 0.), (p(q0), bulge), (p(q1), 0.), (p((0.3, q1.1)), 0.)], Revolution::Full, tol());
            let full = st::at_rest(&full, tol());
            let k = |v: &[(f64, f64)], x: (f64, f64)| crate::Piece::along_x(&v.iter().map(|q| (4. * q.0, 4. * q.1)).collect::<Vec<_>>(), (4. * x.0, 4. * x.1)).body();
            let core = full.clone();
            let s = [0.1, 0.2][r.below(2) as usize];
            let pad = bod(topo::subtract(&k(&[(0., 0.), (-0.25, s), (-0.25, -s)], (0.7, 1.4)), &full, tol()))??;
            let over = bod(topo::subtract(&k(&[(0., -0.3), (0.3, -0.3), (0.3, 0.3), (0., 0.3)], (0.7, 1.4)), &full, tol()))??;
            let a = match r.below(3) {
                0 => bod(topo::union(&bod(topo::union(&core, &pad, tol()))??, &over, tol()))??,
                1 => bod(topo::union(&bod(topo::union(&core, &over, tol()))??, &pad, tol()))??,
                _ => bod(topo::union(&bod(topo::union(&over, &pad, tol()))??, &core, tol()))??,
            };
            let shapes: [&[(f64, f64)]; 8] = [
                &[(0., 0.), (0.2, 0.), (0.2, 0.2), (0., 0.2)], &[(-0.2, 0.), (0., 0.), (0., 0.2), (-0.2, 0.2)],
                &[(-0.2, -0.2), (0., -0.2), (0., 0.), (-0.2, 0.)], &[(-0.2, 0.), (0.2, 0.), (0.2, 0.2), (-0.2, 0.2)],
                &[(0., 0.), (-0.15, 0.2), (-0.2, 0.1)], &[(0., 0.), (-0.2, 0.), (-0.2, -0.15)],
                &[(0., 0.), (0.2, 0.1), (-0.1, 0.2)], &[(-0.2, -0.3), (0.2, -0.3), (0.2, 0.), (-0.2, 0.)],
            ];
            let n = r.below(8) as usize;
            let x = [(0.8, 1.2), (0.7, 1.3)][r.below(2) as usize];
            let mut b = k(shapes[n], x);
            let cut = r.below(3);
            if cut == 1 { b = bod(topo::subtract(&b, &full, tol()))??; }
            if cut == 2 { b = bod(topo::intersect(&b, &full, tol()))??; }
            Some((a, b, vec![core, pad, over], format!("{kind} pad {s} b {n} {x:?} cut {cut}")))
        }
        _ => None,
    }
}

fn turn_body(b: &topo::Body<f64>, axis: geom_core::Vec3<f64>, by: f64) -> topo::Body<f64> {
    let m = geom_core::Affine3::rotation_about_axis(geom_core::Point3::new(0., 0., 0.), axis, by);
    topo::transform_rigid(b, &geom_core::test_support::rigid(&m, tol())).unwrap()
}
