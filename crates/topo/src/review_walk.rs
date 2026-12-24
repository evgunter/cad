//! Review probe: the torus walk, this reading against the old and a truth.
#![allow(clippy::all, clippy::pedantic)]
use super::*;
use crate::region::{as_mutant, review_apart::Rng};

fn circle_edge(c: geom::Curve3<f64>, (t0, t1): (f64, f64), forward: bool, spline: bool) -> RegionEdge<f64> {
    let e = RegionEdge {
        edge: crate::EdgeKey::default(), r#loop: crate::entity::LoopKey::default(), cycle: 0,
        carrier: c, t0, t1, turn: crate::region::fixture_turn(t0, t1), forward, slit: false,
    };
    if spline { fixture_spline_of_arc(&e) } else { e }
}
fn own(r: &mut Rng, s: f64) -> Own {
    let s = s * r.sign();
    let sh = |x, y, z| Own { origin: Vec3::new(x, y, z), ..FACES };
    match (r.next() * 7.0) as u8 {
        0 => FACES, 1 => Own { small: SMALL + s, ..FACES }, 2 => Own { big: BIG + s, ..FACES },
        3 => sh(s, 0.0, 0.0), 4 => sh(0.0, s, 0.0), 5 => sh(0.0, 0.0, s),
        _ => Own { tilt: s / 3.0, ..FACES },
    }
}
impl Own {
    fn at(&self, v: Vec3<f64>) -> Point3<f64> { Point3::origin() + self.origin + self.dir(v) }
    fn par(&self, v: f64) -> geom::Curve3<f64> {
        geom::Curve3::circle(self.at(Vec3::new(0.0, 0.0, self.small * v.sin())), self.dir(Vec3::new(0.0, 0.0, 1.0)),
            geom_core::Size::fixture(self.big + self.small * v.cos()), self.dir(Vec3::new(1.0, 0.0, 0.0)))
    }
    fn mer(&self, u: f64) -> geom::Curve3<f64> {
        let rad = Vec3::new(u.cos(), u.sin(), 0.0);
        geom::Curve3::circle(self.at(rad * self.big), self.dir(rad.cross(Vec3::new(0.0, 0.0, 1.0))),
            geom_core::Size::fixture(self.small), self.dir(rad))
    }
}
fn on_torus(edges: Vec<RegionEdge<f64>>) -> TorusFaceRegion<f64> {
    TorusFaceRegion::on(Charted::record(crate::SurfaceKey::default(), &torus()), geom_brep::FaceSense::ALONG, edges)
}
#[derive(Default, Debug)]
struct Count { n: usize, answered: usize, wrong: usize, wrong_old: usize, differ: usize, lost: usize, new_right: usize, new_wrong: usize, twin_differs: usize }
impl Count {
    fn note(&mut self, now: Option<Option<bool>>, old: Option<Option<bool>>, want: bool) {
        self.n += 1;
        let (now, old) = (now.flatten(), old.flatten());
        self.answered += usize::from(now.is_some());
        self.wrong += usize::from(now == Some(!want));
        self.wrong_old += usize::from(old == Some(!want));
        match (now, old) {
            (Some(a), Some(b)) => self.differ += usize::from(a != b),
            (None, Some(_)) => self.lost += 1,
            (Some(a), None) => if a == want { self.new_right += 1 } else { self.new_wrong += 1 },
            _ => {}
        }
    }
}

fn sweep(seed: u64, splines: bool) {
    let t0 = std::time::Instant::now();
    let mut r = Rng(seed);
    let mut c = Count::default();
    let mut faces = 0;
    let mut kept = [0; 2];
    let mut shown = 0;
    while t0.elapsed().as_secs() < 40 {
        faces += 1;
        let top = r.pick(&[1e-6, 1e-8, 1e-9, 1e-10, 1e-11]);
        let band = Band::new(top * r.pick(&[0.5, 0.1]), top).unwrap();
        // Either the edges together, or each by itself within what a stop allows.
        let stand = r.pick(&[0.0, 0.45, 0.9]) * top;
        let together = own(&mut r, stand);
        let mine = |r: &mut Rng| if stand > 0.5 * top { together } else { own(r, stand) };
        let v0 = r.pick(&[FRAC_PI_2, -FRAC_PI_2, 0.0, 0.3, -1.1, 2.0, FRAC_PI_2 - 1e-4, FRAC_PI_2 + 3e-6]);
        let v1 = r.pick(&[FRAC_PI_2, PI, 0.0, 1.2, 2.6, v0 + 1.0, v0 + 1e-3]);
        if v1 <= v0 + 1e-4 || v1 - v0 > 2.6 { continue }
        let vill = r.next() < 0.5;
        let (phi, w) = (r.within(-3.0, 3.0), r.within(0.3, 2.5));
        let sides = [FACES.villarceau(phi), FACES.villarceau(phi + w)];
        let u_at = |i: usize, v: f64| if vill { foot_at(&sides[i], v).1 } else { phi + w * i as f64 };
        let mut edges = Vec::new();
        for (v, forward) in [(v0, true), (v1, false)] {
            let (a, b) = (u_at(0, v), u_at(1, v));
            let b = a + (b - a).rem_euclid(TAU);
            edges.push(circle_edge(mine(&mut r).par(v), (a, b), forward, splines && r.next() < 0.4));
        }
        for i in 0..2 {
            let o = mine(&mut r);
            let spline = splines && r.next() < 0.7;
            edges.push(if vill {
                let k = o.villarceau(phi + w * i as f64);
                let (ta, tb) = (foot_at(&sides[i], v0).0, foot_at(&sides[i], v1).0);
                let rises = wrap(chart(k.eval(ta + 1e-4)).1 - chart(k.eval(ta)).1) > 0.0;
                let up = i == 1;
                if rises { circle_edge(k, (ta, ta + (tb - ta).rem_euclid(TAU)), up, spline) }
                else { circle_edge(k, (tb, tb + (ta - tb).rem_euclid(TAU)), !up, spline) }
            } else { circle_edge(o.mer(phi + w * i as f64), (v0, v1), i == 1, spline) });
        }
        let region = on_torus(edges);
        for _ in 0..if splines { 12 } else { 60 } {
            let far = |r: &mut Rng| r.sign() * r.log(1.05, 1e7) * top;
            let v = match (r.next() * 4.0) as u8 { 0 => r.within(-PI, PI), 1 => v0 + far(&mut r) / SMALL, 2 => v1 + far(&mut r) / SMALL, _ => r.within(v0, v1) };
            let (ul, ur) = (u_at(0, v), u_at(1, v));
            let rho = BIG + SMALL * v.cos();
            let u = match (r.next() * 3.0) as u8 { 0 => r.within(-PI, PI), 1 => ul + far(&mut r) / rho, _ => ur + far(&mut r) / rho };
            // Past the band from every foot.
            let keep = if stand == 0.0 { 1.1 } else { 3.0 } * top;
            let slant = if vill { 0.2 } else { 1.0 };
            let (dl, dr) = (wrap(u - ul).abs() * rho * slant, wrap(u - ur).abs() * rho * slant);
            let (d0, d1) = (wrap(v - v0).abs() * SMALL, wrap(v - v1).abs() * SMALL);
            let span = (v - v0).rem_euclid(TAU) < v1 - v0;
            let round = (u - ul).rem_euclid(TAU) < (ur - ul).rem_euclid(TAU);
            if (dl < keep || dr < keep) && (span || d0.min(d1) < keep) || d0.min(d1) < keep && (round || dl.min(dr) < keep) { continue }
            let want = span && round;
            let p = torus().eval(u, v);
            let now = region.contains(p, band).ok();
            let old = as_mutant(1, || region.contains(p, band)).ok();
            if (now.flatten() == Some(!want) || now.flatten().is_none() && old.flatten().is_some()) && shown < 6 {
                shown += 1;
                println!("now {now:?} old {old:?} want {want} top {top:e} stand {stand:e} v0 {v0} v1 {v1} vill {vill} (u {u}, v {v}) dl {dl:e} dr {dr:e} d0 {d0:e} d1 {d1:e}");
            }
            if now.flatten().is_some() && old.flatten().is_none() {
                for (j, m) in [8u8, 9].into_iter().enumerate() {
                    kept[j] += usize::from(as_mutant(m, || region.contains(p, band)).ok().flatten().is_some());
                }
            }
            c.note(now, old, want);
        }
    }
    println!("splines {splines} seed {seed}: {faces} faces, {c:?}, of the new kept at root two/two {kept:?}");
}
#[test] fn review_walk_circles_a() { sweep(1, false) }
#[test] fn review_walk_circles_b() { sweep(2, false) }
#[test] fn review_walk_splines_a() { sweep(3, true) }
#[test] fn review_walk_splines_b() { sweep(4, true) }

/// Corners that gape by all that a stop's error allows: an edge `n` off the
/// face and `t` along it, its vertices `pin` from its ends, the meridians'
/// ends the band from those. `split`: whether what the edge stands off is
/// taken from its pin (`miss + pin` within the band, as `EdgeErrors::of` sums
/// them) or both may be a whole band.
fn gaping(split: bool) -> (usize, [usize; 2], [usize; 2]) {
    let t0 = std::time::Instant::now();
    let mut r = Rng(11);
    let (mut n, mut wrong, mut answered) = (0, [0; 2], [0; 2]);
    let mut shown = 0;
    while t0.elapsed().as_secs() < 25 {
        let b = 1e-9;
        let band = Band::new(0.5 * b, b).unwrap();
        let v0 = r.pick(&[0.0, 0.3, 0.8, FRAC_PI_2, 2.0, PI, -0.7]);
        let (off, t) = (r.within(-1.0, 1.0), r.within(-1.0, 1.0));
        let pin = if split { 1.0 - off.abs() } else { 1.0 };
        let mut end = || {
            let (a, k) = (r.within(0.0, TAU), if r.next() < 0.5 { pin } else { pin * r.next() });
            let (vn, vt) = (off + k * a.cos(), t + k * a.sin());
            if vn.abs() > 1.0 { return None }
            let w = f64::sqrt(1.0 - vn * vn);
            Some(vt + if r.next() < 0.6 { r.sign() * w } else { r.within(-w, w) })
        };
        let (Some(l), Some(rr)) = (end(), end()) else { continue };
        let e = Own { small: SMALL + off * b, ..FACES }.par(v0 + t * b / SMALL);
        let (us, v1) = ((0.4, 2.0), v0 + 1.0);
        let region = on_torus(vec![
            circle_edge(e, us, true, false),
            circle_edge(FACES.mer(us.1), (v0 + rr * b / SMALL, v1), true, false),
            circle_edge(FACES.par(v1), us, false, false),
            circle_edge(FACES.mer(us.0), (v0 + l * b / SMALL, v1), false, false),
        ]);
        let v = v0 + r.within(-3.0, 3.0) * b / SMALL;
        let p = torus().eval(r.pick(&[-1.0, 3.5]), v);
        n += 1;
        for m in [0, 1] {
            let got = as_mutant(m, || region.contains(p, band)).ok().flatten();
            answered[m as usize] += usize::from(got.is_some());
            wrong[m as usize] += usize::from(got == Some(true));
            if m == 0 && got == Some(true) && shown < 4 { shown += 1; println!("wrong: v0 {v0} edge ({off:.3},{t:.3}) ends {l:.3} {rr:.3} leg {:.3}", (v - v0) * SMALL / b); }
        }
    }
    println!("split {split}: {n} asked, answered {answered:?}, wrong now/old {wrong:?}");
    (n, answered, wrong)
}
/// The corner that a stop's error without `miss + pin` would allow: an edge
/// `n` off the face, its corners' other edges ending `l` over and `rr` under
/// the leg.
#[test]
fn review_gaping_by_hand() {
    let b = 1e-9;
    let band = Band::new(0.5 * b, b).unwrap();
    for (n, t, l, rr) in [(0.99, 0.2, 1.6, -1.25), (0.99, 0.3, 1.6, -1.3), (0.9, 0.5, 1.6, -1.1), (0.0, 1.05, 1.1, -0.9), (0.0, 0.2, 1.6, -1.25)] {
        for v0 in [0.0, 0.8, FRAC_PI_2, 2.0] {
            for flip in [1.0, -1.0] {
            let e = Own { small: SMALL + flip * n * b, ..FACES }.par(v0 + t * b / SMALL);
            let (us, v1) = ((0.4, 2.0), v0 + 1.0);
            let region = on_torus(vec![
                circle_edge(e, us, true, false),
                circle_edge(FACES.mer(us.1), (v0 + rr * b / SMALL, v1), true, false),
                circle_edge(FACES.par(v1), us, false, false),
                circle_edge(FACES.mer(us.0), (v0 + l * b / SMALL, v1), false, false),
            ]);
            let p = torus().eval(-1.0, v0);
            let got = [0, 1].map(|m| as_mutant(m, || region.contains(p, band)));
            println!("by hand n {:+.2} t {t} ends {l} {rr} v0 {v0:.2}: now {:?} old {:?} (outside)", flip * n, got[0], got[1]);
            }
        }
    }
}

#[test] fn review_gaping_split() { assert_eq!(gaping(true).2[0], 0); }
#[test] fn review_gaping_whole() { gaping(false); }

#[test]
fn review_interval_agrees() {
    let t0 = std::time::Instant::now();
    let mut r = Rng(5);
    let (mut n, mut ans, mut bad, mut lost) = (0, 0, 0, 0);
    while t0.elapsed().as_secs() < 30 {
        let band = Band::new(5e-10, 1e-9).unwrap();
        let (us, vs) = ((0.4, 2.0), (0.3, r.pick(&[FRAC_PI_2, PI, 1.0])));
        let o = own(&mut r, 0.9e-9);
        let region = on_torus(vec![
            circle_edge(o.par(vs.0), us, true, false), circle_edge(o.mer(us.1), vs, true, false),
            circle_edge(o.par(vs.1), us, false, false), circle_edge(o.mer(us.0), vs, false, false)]);
        let v = vs.1 + r.sign() * r.log(3e-9, 1e-1) / SMALL;
        let u = us.0 + r.sign() * r.log(3e-9, 0.3) / BIG;
        let want = v < vs.1 && u > us.0;
        let twin = enclosed(&region);
        let p = torus().eval(u, v);
        let f = region.contains(p, band).ok().flatten();
        let i = twin.contains(p.map(|x| <Interval as geom_core::Real>::from_f64(x)), band).ok().flatten();
        n += 1; ans += usize::from(i.is_some());
        bad += usize::from(i == Some(!want)) + usize::from(f == Some(!want));
        lost += usize::from(f.is_some() && i.is_none());
    }
    println!("Interval: {n} asked, {ans} answered, {bad} wrong, {lost} read at f64 only");
    assert_eq!(bad, 0);
}

/// Corners with no premise but that each stop lies within the band of the face
/// and each edge's end within the band of its vertex: every edge of the
/// corner may stand off, the meridians too.
#[test]
fn review_gaping_no_premise() {
    let t0 = std::time::Instant::now();
    let mut r = Rng(23);
    let b = 1e-9;
    let band = Band::new(0.5 * b, b).unwrap();
    let modes = [0u8, 1, 10, 8, 9];
    let (mut n, mut wrong) = (0, [0; 5]);
    while t0.elapsed().as_secs() < 45 {
        let v0 = r.pick(&[0.0, 0.8, FRAC_PI_2, 2.0]);
        let s = r.sign();
        let (off, t) = (s * r.within(0.85, 1.0), r.within(0.0, 1.0));
        // The greatest gap to each side, less a little.
        let mut end = |way: f64| {
            let m = s * r.pick(&[0.0, 0.05, 0.3, 1.0]) * r.next();
            let k = r.within(1.97, 2.0);
            let gap: f64 = k * k - (off - m) * (off - m);
            (m, t + way * f64::sqrt(gap.max(0.0)))
        };
        let ((ml, l), (mr, rr)) = (end(1.0), end(-1.0));
        if l < 1.0 || rr > -1.0 || off.hypot(t) < 1.0 { continue }
        let mer = |u: f64, m: f64| Own { small: SMALL + m * b, ..FACES }.mer(u);
        let e = Own { small: SMALL + off * b, ..FACES }.par(v0 + t * b / SMALL);
        let (us, v1) = ((0.4, 2.0), v0 + 1.0);
        let region = on_torus(vec![
            circle_edge(e, us, true, false),
            circle_edge(mer(us.1, mr), (v0 + rr * b / SMALL, v1), true, false),
            circle_edge(FACES.par(v1), us, false, false),
            circle_edge(mer(us.0, ml), (v0 + l * b / SMALL, v1), false, false),
        ]);
        let p = torus().eval(r.pick(&[-1.0, 3.5]), v0);
        n += 1;
        for (i, m) in modes.into_iter().enumerate() {
            wrong[i] += usize::from(as_mutant(m, || region.contains(p, band)) == Ok(Some(true)));
        }
    }
    println!("no premise: {n} corners; wrong at the band, old, 1.15, root two, two: {wrong:?}");
}

/// What the newly answered lose at each margin, by the distance past the crest.
#[test]
fn review_margin_costs() {
    let b = 1e-9;
    let band = Band::new(0.5 * b, b).unwrap();
    let (us, v1) = ((0.4, 2.9), FRAC_PI_2);
    let region = on_torus(vec![
        circle_edge(FACES.par(0.3), us, true, false), circle_edge(FACES.mer(us.1), (0.3, v1), true, false),
        circle_edge(FACES.par(v1), us, false, false), circle_edge(FACES.mer(us.0), (0.3, v1), false, false)]);
    for k in [1.05, 1.2, 1.38, 1.45, 1.7, 1.95, 2.05, 3.0, 5.0, 11.0, 33.0, 1e3] {
        let mut read = [0; 4];
        let mut n = 0;
        for i in -20..=20 {
            for side in [1.0, -1.0] {
                let p = torus().eval(us.0 + f64::from(i) * 0.1 * b / BIG, v1 + side * k * b / SMALL);
                n += 1;
                for (j, m) in [1u8, 0, 8, 9].into_iter().enumerate() {
                    let got = as_mutant(m, || region.contains(p, band)).ok().flatten();
                    read[j] += usize::from(got.is_some());
                }
            }
        }
        println!("{k} bands from the crest, by the corner: {n} asked, read old/band/root two/two {read:?}");
    }
}
