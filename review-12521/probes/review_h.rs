//! Reviewer probe H.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::disallowed_methods,
    missing_docs,
    dead_code,
    unused
)]
#[path = "screw_walls_cut_square.rs"]
mod screw_walls_cut_square;
#[path = "screw_walls_turned_and_bored.rs"]
mod screw_walls_turned_and_bored;
#[path = "sections_swept_along_a_screw.rs"]
mod sections_swept_along_a_screw;
mod h {
    use super::screw_walls_cut_square::{Pose, bar_volume};
    use super::screw_walls_turned_and_bored::climb_within;
    use super::sections_swept_along_a_screw::{DEPTH, P, R, m6_climb, p2, tol};
    use geom_core::{Point2, Point3, Tol, Vec3};
    use profile::{ConstructedProfile, Start, start};
    use std::collections::BTreeMap;
    use std::f64::consts::PI;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use topo::{AtRestBody, BooleanResult};
    pub struct Rng(pub u64);
    impl Rng {
        fn n(&mut self) -> f64 {
            self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
            ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
        }
        fn r(&mut self, a: f64, b: f64) -> f64 {
            a + (b - a) * self.n()
        }
        fn pose(&mut self, far: f64) -> Pose {
            loop {
                let mut v = || Vec3::new(self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0));
                let (a, b) = (v(), v());
                if a.norm() < 0.2 || a.normalize().cross(b).norm() < 0.2 {
                    continue;
                }
                let w = a.normalize();
                let u = w.cross(b).normalize();
                let o = Point3::new(self.r(-far, far), self.r(-far, far), self.r(-far, far));
                return Pose {
                    o,
                    u,
                    v: w.cross(u),
                    w,
                };
            }
        }
    }
    fn env<T: std::str::FromStr>(k: &str, d: T) -> T {
        std::env::var(k)
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(d)
    }
    type B = AtRestBody<f64>;
    fn op(r: impl FnOnce() -> Result<BooleanResult<f64>, topo::BooleanError>) -> Result<B, String> {
        match catch_unwind(AssertUnwindSafe(r)) {
            Err(_) => Err("PANIC".into()),
            Ok(Err(e)) => Err(format!("{e:?}").chars().take(330).collect()),
            Ok(Ok(BooleanResult::Empty)) => Err("EMPTY".into()),
            Ok(Ok(BooleanResult::Body(b))) => Ok(b.body),
        }
    }
    pub fn vol(b: &B) -> Result<(f64, f64, f64), String> {
        catch_unwind(AssertUnwindSafe(|| {
            topo::validate_geometric(b, tol()).map_err(|e| {
                format!("INVALID {e:?}")
                    .chars()
                    .take(300)
                    .collect::<String>()
            })?;
            let m = topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol()))
                .map_err(|e| format!("{e:?}").chars().take(300).collect::<String>())?
                .met()
                .map_err(|e| format!("unmet"))?;
            let e = m.enclosure();
            let (lo, hi) = e.volume.unwrap().pair();
            Ok((0.5 * (lo + hi), 0.5 * (hi - lo), e.surface_area))
        }))
        .unwrap_or(Err("PANIC".into()))
    }
    /// rows of every iso-line-described wall: runs; returns (edges, biggest step of values at a shared joint in v, distinct)
    pub fn rows(b: &B, show: bool) -> (usize, f64) {
        let (mut n, mut big) = (0, 0.0f64);
        for (f, _) in b.faces() {
            let k = b.get_face(f).unwrap().surface;
            let Ok(s) = b.face_surface(f) else { continue };
            if !matches!(s.kind(), geom::SurfaceKind::Nurbs) && s.screw().is_none() {
                continue;
            }
            for (cycle, _) in b.face(f).unwrap().cycle_loops() {
                let rs: Vec<Option<f64>> = cycle
                    .edges()
                    .into_iter()
                    .map(|m| {
                        let c = m.edge.certified()?;
                        match c.description() {
                            geom_brep::EdgeDescription::Chart(on)
                                if on.surface == k && !on.wrap =>
                            {
                                match &*on.pcurve {
                                    geom_brep::Pcurve::IsoLine { line, .. }
                                        if line.axis == geom_brep::ssi::ChartAxis::V =>
                                    {
                                        Some(line.value)
                                    }
                                    _ => None,
                                }
                            }
                            _ => None,
                        }
                    })
                    .collect();
                if show {
                    println!("   face {f:?} {rs:?}");
                }
                for i in 0..rs.len() {
                    if let (Some(a), Some(c)) = (rs[i], rs[(i + 1) % rs.len()]) {
                        if rs.len() > 1 {
                            n += 1;
                            big = big.max((a - c).abs());
                        }
                    }
                }
            }
        }
        (n, big)
    }
    #[derive(Default)]
    struct T(BTreeMap<String, usize>, f64);
    impl T {
        fn add(&mut self, k: String) {
            *self.0.entry(k.chars().take(95).collect()).or_default() += 1;
        }
        fn check(
            &mut self,
            kind: &str,
            what: &str,
            r: Result<B, String>,
            want: f64,
            slack: f64,
        ) -> Option<B> {
            match r {
                Err(e) => {
                    self.add(format!("{kind} op {e}"));
                    println!("REF {kind} {what}: {e}");
                    None
                }
                Ok(b) => {
                    let (n, s) = rows(&b, false);
                    if s > 0.0 {
                        self.add(format!("{kind} STEPPED joints"));
                        println!("STEP {kind} {what} {s:e}");
                        rows(&b, true);
                    }
                    match vol(&b) {
                        Err(e) => {
                            self.add(format!("{kind} vol {e}"));
                            println!("VOL {kind} {what}: {e}");
                        }
                        Ok((v, p, a)) => {
                            let d = (v - want).abs();
                            let u = d / (tol().eps() * a);
                            self.1 = self.1.max(u);
                            if d > p + slack + tol().eps() / 3.9 * a + 1e-13 * v.abs() {
                                self.add(format!("{kind} WRONG"));
                                println!(
                                    "WRONG {kind} {what}: d {:e} = {u:.3} eps.A pad {p:e}",
                                    v - want
                                );
                            } else {
                                self.add(format!("{kind} ok"));
                            }
                        }
                    }
                    Some(b)
                }
            }
        }
        fn end(&self) {
            for (k, n) in &self.0 {
                println!("TALLY {n:5} {k}");
            }
            println!("TALLY worst {:.3} eps.A", self.1);
        }
    }
    fn cut(t: &B, p: &Pose, a: f64, b: f64) -> Result<B, String> {
        op(|| topo::intersect(t, &p.plate((a, b)), tol()))
    }
    fn split(b: &B, p: &Pose, h: f64) -> Result<Vec<B>, String> {
        let pl = topo::SplitPlane {
            origin: p.o + p.w * h,
            normal: geom_core::UnitVec3::along(p.w),
        };
        catch_unwind(AssertUnwindSafe(|| {
            topo::split(b, &pl, tol())
                .map_err(|e| format!("{e:?}").chars().take(250).collect::<String>())
                .map(|r| {
                    [r.above, r.below]
                        .into_iter()
                        .filter_map(|p| p.body().cloned())
                        .collect()
                })
        }))
        .unwrap_or(Err("PANIC".into()))
    }
    #[test]
    fn many() {
        let mut g = Rng(env("RH_SEED", 1));
        let n: usize = env("RH_N", 20);
        let mut t = T::default();
        let after = env("RH_AFTER", 1);
        for i in 0..n {
            let pose = if i % 4 == 0 {
                Pose::upright()
            } else if i % 4 == 1 {
                Pose::leaning()
            } else {
                g.pose(env("RH_FAR", 0.5))
            };
            let hand = if g.n() < 0.5 { 1.0 } else { -1.0 };
            let slide = g.r(0.0, 1.0) * P;
            let turns = [0.5, 0.75, 0.9, 1.0, 1.5, 2.0][(g.n() * 6.0) as usize]
                + if g.n() < 0.4 { g.r(-0.2, 0.2) } else { 0.0 };
            let lo = if g.n() < 0.5 { 0.0 } else { 0.25 };
            let hi = lo + turns;
            let (r1, r2) = (g.r(2.0e-3, 3.4e-3), g.r(2.0e-3, 3.4e-3));
            let h = g.r(0.3e-3, 2.0e-3);
            let what = format!(
                "#{i} hand {hand} slide {:.3} [{lo},{hi:.4}] r {r1:.5} {r2:.5}",
                slide / P
            );
            let th = pose.thread((slide, hand), (-0.5 * P, 3.0 * P));
            let Ok(c) = cut(&th, &pose, lo * P, hi * P) else {
                t.add("cut refused".into());
                continue;
            };
            let own = turns * m6_climb();
            let Some(c) = t.check("cut", &what, Ok(c), own, 0.0) else {
                continue;
            };
            let (up, dn) = (
                pose.bar(r1, (hi * P, hi * P + h)),
                pose.bar(r2, (lo * P - h, lo * P)),
            );
            let a1 = t.check(
                "top",
                &what,
                op(|| topo::union(&c, &up, tol())),
                own + bar_volume(r1, h),
                0.0,
            );
            let b1 = t.check(
                "top rev",
                &what,
                op(|| topo::union(&up, &c, tol())),
                own + bar_volume(r1, h),
                0.0,
            );
            if let (Some(a), Some(b)) = (&a1, &b1) {
                let v = |b: &B| {
                    let mut v: Vec<u64> = vec![];
                    for (f, _) in b.faces() {
                        let k = b.get_face(f).unwrap().surface;
                        if b.face_surface(f).unwrap().screw().is_none() {
                            continue;
                        }
                        for (cy, _) in b.face(f).unwrap().cycle_loops() {
                            for m in cy.edges() {
                                if let geom_brep::EdgeDescription::Chart(on) =
                                    m.edge.certified().unwrap().description()
                                {
                                    if let geom_brep::Pcurve::IsoLine { line, .. } = &*on.pcurve {
                                        v.push(line.value.to_bits())
                                    }
                                }
                            }
                        }
                    }
                    v.sort();
                    v.dedup();
                    v
                };
                t.add(format!("order same row values {}", v(a) == v(b)));
            }
            let Some(a) = a1 else { continue };
            let want = own + bar_volume(r1, h) + bar_volume(r2, h);
            let Some(ab) = t.check("both", &what, op(|| topo::union(&a, &dn, tol())), want, 0.0)
            else {
                continue;
            };
            if after == 0 {
                continue;
            }
            // further: cut the bolt at mid thread; at the shank's own plane; bore it; split
            let mid = 0.5 * (lo + hi);
            let w2 = (hi - mid) * m6_climb() + bar_volume(r1, h);
            t.check(
                "after mid",
                &what,
                op(|| topo::intersect(&ab, &pose.plate((mid * P, 9.0 * P)), tol())),
                w2,
                0.0,
            );
            t.check(
                "after flush",
                &what,
                op(|| topo::intersect(&ab, &pose.plate((-9.0 * P, hi * P)), tol())),
                own + bar_volume(r2, h),
                0.0,
            );
            t.check(
                "after bore",
                &what,
                op(|| topo::subtract(&ab, &pose.bar(1.2e-3, (-9.0 * P, 9.0 * P)), tol())),
                want - bar_volume(1.2e-3, 2.0 * h + turns * P),
                0.0,
            );
            match split(&ab, &pose, mid * P) {
                Err(e) => t.add(format!("split {e}")),
                Ok(v) => {
                    let s: f64 = v.iter().map(|b| vol(b).map_or(f64::NAN, |x| x.0)).sum();
                    t.add(format!(
                        "split ok {}",
                        (s - want).abs() < tol().eps() * 3e-4 + 1e-13
                    ));
                }
            }
            t.add(format!(
                "mesh {}",
                match catch_unwind(AssertUnwindSafe(|| mesh::tessellate(&ab, 5e-5, tol())
                    .map_err(|e| format!("{e:?}"))
                    .and_then(|m| mesh::validate::check_mesh(&m)
                        .map(|_| ())
                        .map_err(|e| format!("{e:?}")))))
                {
                    Ok(Ok(())) => "ok".into(),
                    x => format!("{x:?}"),
                }
            ));
            match step_export::step_string(&ab, &step_export::StepOptions::default(), tol()) {
                Ok(s) => t.add("step out ok".into()),
                Err(e) => t.add(format!("step out {e:?}")),
            }
        }
        t.end();
    }
    /// shank end off the cut end by d
    #[test]
    fn offs() {
        let mut t = T::default();
        let eps = tol().eps();
        let mut g = Rng(env("RH_SEED", 3));
        for k in [
            -1000.0, -100.0, -30.0, -11.0, -3.0, -0.95, -0.5, 0.3, 0.5, 0.95, 1.5, 3.0, 11.0, 100.0,
        ] {
            for i in 0..env("RH_N", 3) {
                let pose = if i == 0 { Pose::upright() } else { g.pose(0.2) };
                let hand = if i % 2 == 0 { 1.0 } else { -1.0 };
                let th = pose.thread((g.r(0.0, 1.0) * P, hand), (0.0, 2.0 * P));
                let end = 0.9 * P;
                let Ok(c) = cut(&th, &pose, -P, end) else {
                    continue;
                };
                let d = k * eps;
                let r = 2.8e-3;
                let sh = pose.bar(r, (end + d, end + 1e-3));
                let lap = if d < 0.0 {
                    -d * climb_within(r) / P
                } else {
                    0.0
                };
                let want = 0.9 * m6_climb() + bar_volume(r, 1e-3 - d) - lap;
                t.check(
                    &format!("shank off {k} eps"),
                    &format!("{i}"),
                    op(|| topo::union(&c, &sh, tol())),
                    want,
                    0.0,
                );
                t.check(
                    &format!("shank off {k} eps rev"),
                    &format!("{i}"),
                    op(|| topo::union(&sh, &c, tol())),
                    want,
                    0.0,
                );
            }
        }
        t.end();
    }
    /// a real step: the inner part of the end counterbored d lower; the thread cut twice
    #[test]
    fn steps() {
        let mut t = T::default();
        let eps = tol().eps();
        let mut g = Rng(env("RH_SEED", 5));
        for d in [
            0.3 * eps,
            0.9 * eps,
            2.0 * eps,
            5.0 * eps,
            9.0 * eps,
            11.0 * eps,
            20.0 * eps,
            100.0 * eps,
            1e-9,
            1e-8,
            1e-7,
            1e-6,
            1e-5,
        ] {
            for i in 0..env("RH_N", 3) {
                let pose = if i == 0 { Pose::upright() } else { g.pose(0.2) };
                let hand = if i % 2 == 0 { 1.0 } else { -1.0 };
                let th = pose.thread((g.r(0.0, 1.0) * P, hand), (0.0, 2.0 * P));
                let end = 0.9 * P;
                let Ok(c) = cut(&th, &pose, -P, end) else {
                    continue;
                };
                let r = 2.8e-3;
                let own = 0.9 * m6_climb();
                let k = format!("{d:.2e}");
                let want = own - d * climb_within(r) / P;
                let s = t.check(
                    &format!("counterbore {k}"),
                    &format!("{i}"),
                    op(|| topo::subtract(&c, &pose.bar(r, (end - d, end + P)), tol())),
                    want,
                    0.0,
                );
                if let Some(s) = s {
                    t.check(
                        &format!("counterbore {k} then shank"),
                        &format!("{i}"),
                        op(|| topo::union(&s, &pose.bar(2.6e-3, (end - d, end + P)), tol())),
                        want + bar_volume(2.6e-3, P + d),
                        0.0,
                    );
                    t.check(
                        &format!("counterbore {k} then wide shank"),
                        &format!("{i}"),
                        op(|| topo::union(&s, &pose.bar(3.5e-3, (end, end + P)), tol())),
                        want + bar_volume(3.5e-3, P),
                        0.0,
                    );
                }
                // pair of cuts: cut again d lower, everything; then a shank
                if let Ok(c2) = cut(&c, &pose, -P, end - d) {
                    t.check(
                        &format!("cut twice {k} then shank"),
                        &format!("{i}"),
                        op(|| topo::union(&c2, &pose.bar(r, (end - d, end + P)), tol())),
                        own - d * m6_climb() / P + bar_volume(r, P + d),
                        0.0,
                    );
                } else {
                    t.add(format!("cut twice {k} refused"));
                }
            }
        }
        t.end();
    }
    /// three and more edges: nested tubes on the cut end, each at its own hair
    #[test]
    fn chains() {
        let mut t = T::default();
        let eps = tol().eps();
        let mut g = Rng(env("RH_SEED", 7));
        let f = env("RH_F", 0.0);
        for i in 0..env("RH_N", 6) {
            let pose = if i == 0 { Pose::upright() } else { g.pose(0.3) };
            let hand = if i % 2 == 0 { 1.0 } else { -1.0 };
            let th = pose.thread((g.r(0.0, 1.0) * P, hand), (0.0, 2.0 * P));
            let end = [0.9, 1.0][i % 2] * P;
            let Ok(c) = cut(&th, &pose, -P, end) else {
                continue;
            };
            let (a, b) = (f * eps, -f * eps);
            let tube = |lo: f64, hi: f64, z: f64| {
                op(|| {
                    topo::subtract(
                        &pose.bar(hi, (end + z, end + P)),
                        &pose.bar(lo, (end - P, end + 2.0 * P)),
                        tol(),
                    )
                })
                .unwrap()
            };
            let (s1, s2) = (
                pose.bar(2.55e-3, (end + a, end + P)),
                tube(2.7e-3, 2.85e-3, b),
            );
            let (v1, v2) = (
                bar_volume(2.55e-3, P),
                bar_volume(2.85e-3, P) - bar_volume(2.7e-3, P),
            );
            let own = end / P * m6_climb();
            let sl = f * eps * 6e-5;
            let w = format!("{i}");
            let x = t.check("bar", &w, op(|| topo::union(&c, &s1, tol())), own + v1, sl);
            if let Some(x) = x {
                t.check(
                    "bar,tube",
                    &w,
                    op(|| topo::union(&x, &s2, tol())),
                    own + v1 + v2,
                    sl,
                );
                t.check(
                    "tube<-,bar",
                    &w,
                    op(|| topo::union(&s2, &x, tol())),
                    own + v1 + v2,
                    sl,
                );
            }
            let y = t.check("tube", &w, op(|| topo::union(&c, &s2, tol())), own + v2, sl);
            if let Some(y) = y {
                t.check(
                    "tube,bar",
                    &w,
                    op(|| topo::union(&y, &s1, tol())),
                    own + v1 + v2,
                    sl,
                );
            }
            // both at once, as one operand of two solids
            match op(|| topo::union(&s1, &s2, tol())) {
                Ok(two) => {
                    t.check(
                        "two solids",
                        &w,
                        op(|| topo::union(&c, &two, tol())),
                        own + v1 + v2,
                        sl,
                    );
                    t.check(
                        "two solids rev",
                        &w,
                        op(|| topo::union(&two, &c, tol())),
                        own + v1 + v2,
                        sl,
                    );
                }
                Err(e) => t.add(format!("two {e}")),
            }
            // uncut thread less a tool whose end is two rings at two hairs: every row new
            if let Ok(two) = op(|| {
                topo::union(
                    &pose.bar(2.7e-3, (end + a, end + 3.0 * P)),
                    &tube(2.7e-3, 4e-3, b),
                    tol(),
                )
            }) {
                rows(&two, false);
                t.check(
                    "two-plane tool",
                    &w,
                    op(|| topo::subtract(&c, &two, tol())),
                    own,
                    1.0,
                );
            }
        }
        t.end();
    }
    /// coil of one or two sides: closed rims
    /// every row of a run new: the cut and the shank in one operation, and a second body's end beside the first's, at hairs
    #[test]
    fn fresh() {
        let mut t = T::default();
        let eps = tol().eps();
        let mut g = Rng(env("RH_SEED", 21));
        let f = env("RH_F", 0.0);
        for i in 0..env("RH_N", 12) {
            let pose = if i == 0 { Pose::upright() } else { g.pose(0.3) };
            let hand = if i % 2 == 0 { 1.0 } else { -1.0 };
            let th = pose.thread((g.r(0.0, 1.0) * P, hand), (0.0, 2.0 * P));
            let end = [0.9, 1.0, 0.77][i % 3] * P;
            let own = end / P * m6_climb();
            let w = format!("{i}");
            let (a, b) = (end + f * eps, end - f * eps);
            let sl = f * eps * 6e-5;
            // the same bodies placed from another origin: other roundings of one plane
            let far = Pose {
                o: pose.o - pose.w * 0.37,
                u: pose.u,
                v: pose.v,
                w: pose.w,
            };
            let bar2 = |r: f64, z0: f64, z1: f64| far.bar(r, (z0 + 0.37, z1 + 0.37));
            let ring = op(|| {
                topo::subtract(
                    &pose.bar(4e-3, (b, end + 3.0 * P)),
                    &pose.bar(2.8e-3, (end - P, end + 4.0 * P)),
                    tol(),
                )
            });
            let Ok(ring) = ring else { continue };
            let tool = op(|| topo::union(&ring, &bar2(2.7e-3, a, end + 3.0 * P), tol()));
            if let Ok(tool) = tool {
                println!("tool solids {}", tool.solids().count());
                let keep =
                    own + (2.0 * P - end) / P * (climb_within(2.8e-3) - climb_within(2.7e-3));
                t.check(
                    "ring and bar tool",
                    &w,
                    op(|| topo::subtract(&th, &tool, tol())),
                    keep,
                    sl,
                );
            }
            let tool = op(|| topo::union(&ring, &bar2(2.8e-3, a, end + 3.0 * P), tol()));
            match tool {
                Ok(tool) => {
                    println!(
                        "tool faces {} solids {}",
                        tool.faces().count(),
                        tool.solids().count()
                    );
                    t.check(
                        "one tool of two planes",
                        &w,
                        op(|| topo::subtract(&th, &tool, tol())),
                        own,
                        sl,
                    );
                }
                Err(e) => t.add(format!("tool {e}")),
            }
            // stepped plate with the shank in one: thread meets (plate + bar)
            if let Ok(tool) = op(|| {
                topo::union(
                    &pose.plate((-P, end)),
                    &bar2(2.7e-3, a, end + 3.0 * P),
                    tol(),
                )
            }) {
                t.check(
                    "plate and bar meet",
                    &w,
                    op(|| topo::intersect(&th, &tool, tol())),
                    own + (2.0 * P - end) / P * climb_within(2.7e-3),
                    sl,
                );
            }
            let Ok(c) = cut(&th, &pose, -P, end) else {
                continue;
            };
            let bolt = t.check(
                "far shank",
                &w,
                op(|| topo::union(&c, &bar2(2.8e-3, a, end + P), tol())),
                own + bar_volume(2.8e-3, P),
                sl,
            );
            if let Some(b0) = bolt {
                t.check(
                    "far shank then nut flush",
                    &w,
                    op(|| topo::union(&b0, &ring, tol())),
                    own + bar_volume(2.8e-3, P) + bar_volume(4e-3, 3.0 * P)
                        - bar_volume(2.8e-3, 3.0 * P),
                    sl,
                );
                t.check(
                    "shank cut off again",
                    &w,
                    op(|| topo::subtract(&b0, &bar2(3.3e-3, end, end + 2.0 * P), tol())),
                    own,
                    sl,
                );
                t.check(
                    "shank cut off, new shank",
                    &w,
                    op(|| topo::subtract(&b0, &bar2(3.3e-3, end, end + 2.0 * P), tol())).and_then(
                        |c| op(|| topo::union(&c, &pose.bar(2.6e-3, (end, end + P)), tol())),
                    ),
                    own + bar_volume(2.6e-3, P),
                    sl,
                );
            }
        }
        t.end();
    }
    #[test]
    fn coils() {
        let mut t = T::default();
        let mut g = Rng(env("RH_SEED", 9));
        for i in 0..env("RH_N", 12) {
            let pose = if i == 0 { Pose::upright() } else { g.pose(0.3) };
            let hand = if i % 2 == 0 { 1.0 } else { -1.0 };
            let (about, wire) = (5e-3, 0.5e-3);
            let coil = pose.coil((about, wire), hand * 2.0 * P, 1.0);
            let part = [0.9, 0.5, 0.31][i % 3];
            let h = part * 2.0 * P;
            let Ok(c) = op(|| topo::subtract(&coil, &pose.bar(7e-3, (h, 10.0 * P)), tol())) else {
                t.add("coil cut refused".into());
                continue;
            };
            let own = PI * wire * wire * 2.0 * PI * about * part;
            let w = format!("{i} part {part}");
            t.check("coil", &w, Ok(c.clone()), own, 0.0);
            if i < 2 {
                rows(&c, true);
            }
            for r in [4.8e-3, 5.0e-3, 5.2e-3, 7.0e-3] {
                let b = pose.bar(r, (h, h + P));
                t.check(
                    &format!("coil bar {r}"),
                    &w,
                    op(|| topo::union(&c, &b, tol())),
                    own + bar_volume(r, P),
                    0.0,
                );
                t.check(
                    &format!("coil bar {r} rev"),
                    &w,
                    op(|| topo::union(&b, &c, tol())),
                    own + bar_volume(r, P),
                    0.0,
                );
            }
        }
        t.end();
    }
    /// other walls: loft, swept, cone
    #[test]
    fn others() {
        let mut t = T::default();
        let mut g = Rng(env("RH_SEED", 11));
        let prof = |pose: &Pose, h: f64, pts: &[(f64, f64, f64)]| {
            let l = profile::test_support::bulge_loop(
                pts.iter().map(|&(x, y, b)| (p2(x, y), b)).collect(),
            );
            profile::Profile::new(pose.square(h), vec![l])
                .validate(tol())
                .unwrap()
        };
        for i in 0..env("RH_N", 8) {
            let pose = if i == 0 {
                Pose::upright()
            } else if i == 1 {
                Pose::leaning()
            } else {
                g.pose(0.3)
            };
            let a = 3e-3;
            let sq = |s: f64, tw: f64| -> Vec<(f64, f64, f64)> {
                (0..4)
                    .map(|k| {
                        let th = PI / 4.0 + PI / 2.0 * k as f64 + tw;
                        (a * s * th.cos(), a * s * th.sin(), 0.0)
                    })
                    .collect()
            };
            let sq2 = |s: f64, tw: f64, b: f64| -> Vec<(f64, f64, f64)> {
                sq(s, tw).into_iter().map(|(x, y, _)| (x, y, b)).collect()
            };
            let len = 3e-3;
            let end = len * [0.37, 0.5, 0.63][i % 3];
            let mk: Vec<(&str, Result<B, String>)> = vec![
                (
                    "loft twisted",
                    sweep::loft_profiles(
                        &[
                            prof(&pose, 0.0, &sq(1.0, 0.0)),
                            prof(&pose, len, &sq(0.8, 0.4)),
                        ],
                        &sweep::LoftMatch::InOrder,
                        1,
                        tol(),
                    )
                    .map(|l| l.body)
                    .map_err(|e| format!("{e:?}").chars().take(200).collect()),
                ),
                (
                    "loft arcs",
                    sweep::loft_profiles(
                        &[
                            prof(&pose, 0.0, &sq2(1.0, 0.0, 0.2)),
                            prof(&pose, len, &sq2(0.8, 0.0, 0.3)),
                        ],
                        &sweep::LoftMatch::InOrder,
                        1,
                        tol(),
                    )
                    .map(|l| l.body)
                    .map_err(|e| format!("{e:?}").chars().take(200).collect()),
                ),
                (
                    "loft cubic",
                    sweep::loft_profiles(
                        &[
                            prof(&pose, 0.0, &sq(1.0, 0.0)),
                            prof(&pose, len / 3.0, &sq(1.1, 0.1)),
                            prof(&pose, 2.0 * len / 3.0, &sq(0.9, 0.2)),
                            prof(&pose, len, &sq(0.8, 0.3)),
                        ],
                        &sweep::LoftMatch::InOrder,
                        3,
                        tol(),
                    )
                    .map(|l| l.body)
                    .map_err(|e| format!("{e:?}").chars().take(200).collect()),
                ),
                ("cone", {
                    let l = profile::test_support::bulge_loop(vec![
                        (p2(0.0, 0.0), 0.0),
                        (p2(3e-3, 0.0), 0.0),
                        (p2(2.2e-3, len), 0.0),
                        (p2(0.0, len), 0.0),
                    ]);
                    sweep::revolve(
                        &profile::Profile::new(pose.along(0.0), vec![l])
                            .validate(tol())
                            .unwrap(),
                        sweep::RevolveAxis {
                            origin: p2(0.0, 0.0),
                            dir: geom_core::Vec2::new(0.0, 1.0),
                        },
                        sweep::Revolution::Full,
                        tol(),
                    )
                    .map(|r| r.body)
                    .map_err(|e| format!("{e:?}").chars().take(200).collect())
                }),
            ];
            for (k, b) in mk {
                let b = match b {
                    Ok(b) => b,
                    Err(e) => {
                        t.add(format!("{k} build {e}"));
                        continue;
                    }
                };
                let c = match cut(&b, &pose, -1e-3, end) {
                    Ok(c) => c,
                    Err(e) => {
                        t.add(format!("{k} cut {e}"));
                        continue;
                    }
                };
                let Ok((own, p0, _)) = vol(&c) else {
                    t.add(format!("{k} cut vol"));
                    println!("{k} cut vol {:?}", vol(&c));
                    continue;
                };
                if i == 0 {
                    println!("{k}");
                    rows(&c, true);
                }
                // shank off the middle, leaving part of the rim
                for (rn, r, dx) in [
                    ("thin", 1.0e-3, 0.0),
                    ("off rim", 1.5e-3, 1.6e-3),
                    ("wide", 5e-3, 0.0),
                ] {
                    let q = Pose {
                        o: pose.o + pose.u * dx + pose.v * (0.31 * dx),
                        u: pose.u,
                        v: pose.v,
                        w: pose.w,
                    };
                    let s = q.bar(r, (end, end + 1e-3));
                    for rev in [false, true] {
                        t.check(
                            &format!("{k} {rn}"),
                            &format!("{i} {rev}"),
                            if rev {
                                op(|| topo::union(&s, &c, tol()))
                            } else {
                                op(|| topo::union(&c, &s, tol()))
                            },
                            own + bar_volume(r, 1e-3),
                            2.0 * p0,
                        );
                    }
                }
            }
        }
        t.end();
    }
}
