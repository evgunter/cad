//! A review's oracle for a cone of several passes, from the angles alone.
use super::*;
use geom_core::Tol;

struct R(u64);
impl R {
    fn f(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let x = (self.0 ^ (self.0 >> 31)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        (x >> 11) as f64 / (1u64 << 53) as f64
    }
    fn n(&mut self, n: usize) -> usize {
        ((self.f() * n as f64) as usize).min(n - 1)
    }
}

/// Stretches held, counterclockwise in degrees, and the struts inside them.
#[derive(Clone, Debug)]
struct Held {
    on: Vec<(f64, f64)>,
    struts: Vec<f64>,
}

fn random(r: &mut R, near: &[f64], hair: f64) -> Held {
    let n = 1 + r.n(5);
    loop {
        let mut at: Vec<f64> = (0..2 * n)
            .map(|_| match r.n(6) {
                0 if !near.is_empty() => near[r.n(near.len())],
                1 if !near.is_empty() => {
                    near[r.n(near.len())] + hair * [-30.0, 30.0, 300.0, -300.0, 0.1, -0.1][r.n(6)]
                }
                2 => 15.0 * r.n(24) as f64,
                _ => 360.0 * r.f(),
            })
            .map(|a| a.rem_euclid(360.0))
            .collect();
        at.sort_by(f64::total_cmp);
        // Now and then a notch or a piece a hair wide.
        if r.n(4) == 0 && n > 1 {
            let i = r.n(2 * n - 1);
            at[i + 1] = at[i] + hair * [30.0, 1000.0][r.n(2)];
        }
        let gap = |i: usize| (at[(i + 1) % (2 * n)] - at[i]).rem_euclid(360.0);
        if at.windows(2).any(|w| w[0] >= w[1]) || (0..2 * n).any(|i| gap(i) < 20.0 * hair) {
            continue;
        }
        let odd = r.n(2);
        let on: Vec<_> = (0..n)
            .map(|k| {
                let lo = at[(2 * k + odd) % (2 * n)];
                (lo, lo + gap((2 * k + odd) % (2 * n)))
            })
            .collect();
        let mut struts = Vec::new();
        for &(lo, hi) in &on {
            if r.n(4) == 0 && hi - lo > 1.0 {
                struts.push(lo + (hi - lo) * (0.1 + 0.8 * r.f()));
            }
        }
        return Held { on, struts };
    }
}

/// The widest stretch of `x` and `y` in common.
fn common(x: &Held, y: &Held) -> f64 {
    let mut most = 0.0_f64;
    for a in &x.on {
        for b in &y.on {
            for turn in [-720.0, -360.0, 0.0, 360.0, 720.0] {
                most = most.max(a.1.min(b.1 + turn) - a.0.max(b.0 + turn));
            }
        }
    }
    most
}

#[test]
fn rv_passes_against_the_angles() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    // Edges that lend their names: the reading asks only that they are lines.
    let ring: Vec<_> = (0..12)
        .map(|i| {
            let a = f64::from(i) * 0.5;
            (a.cos(), a.sin())
        })
        .collect();
    let body = crate::test_support_fixtures::prism_z::<f64>(&ring, 0.0, 1.0, tol).body;
    let geo = snapshot(&body);
    let names: Vec<EdgeKey> = body.edges().map(|(e, _)| e).collect();
    assert!(names.iter().all(|&e| geo.line_edge(e).is_some()));
    let reach = geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(1.0));
    let hair = band.zero().to_degrees();
    let ray = |deg: f64, e: usize, ahead| {
        let (sin, cos) = deg.to_radians().sin_cos();
        Ray {
            side: crate::validate::WedgeSide::along(
                UnitVec3::squared(Vec3::new(cos, sin, 0.0)),
                reach,
            ),
            runs: Runs::Edge(names[e], 0.0),
            ahead,
        }
    };
    let cone = |h: &Held, r: &mut R, base: usize| {
        let mut from: Vec<_> =
            h.on.iter()
                .enumerate()
                .map(|(i, s)| ray(s.0, base + i, true))
                .collect();
        let mut to: Vec<_> =
            h.on.iter()
                .enumerate()
                .map(|(i, s)| ray(s.1, base + 5 + i, true))
                .collect();
        for (i, &s) in h.struts.iter().enumerate() {
            from.push(ray(s, base + 10 + i, true));
            to.push(ray(s, base + 10 + i, true));
        }
        for i in (1..to.len()).rev() {
            to.swap(i, r.n(i + 1));
        }
        for i in (1..from.len()).rev() {
            from.swap(i, r.n(i + 1));
        }
        Cone::Passes(
            from.into_iter()
                .zip(to)
                .map(|(from, to)| Corner { from, to })
                .collect(),
        )
    };
    let mut r = R(std::env::var("RV_SEED").map_or(1, |s| s.parse().unwrap()) * 7907);
    let mut tally = std::collections::BTreeMap::<&str, usize>::new();
    let mut bad = 0;
    for k in 0..std::env::var("RV_N").map_or(5_000, |s| s.parse().unwrap()) {
        let x = random(&mut r, &[], hair);
        let near: Vec<f64> =
            x.on.iter()
                .flat_map(|s| [s.0, s.1])
                .chain(x.struts.iter().copied())
                .collect();
        let y = random(&mut r, &near, hair);
        let facing = if r.n(2) == 0 {
            Facing::Same
        } else {
            Facing::Opposite
        };
        let leaving = RayReader {
            body: &body,
            geo: &geo,
            axis: Vec3::new(0.0, 0.0, 1.0),
            angles: Angles::Asked,
            band,
            escalated: core::cell::Cell::default(),
        };
        let (cx, cy) = (cone(&x, &mut r, 0), cone(&y, &mut r, 18));
        // `y` as its own face states it: about its own normal, so mirrored when opposed.
        let stated = match (&cy, facing) {
            (Cone::Passes(p), Facing::Opposite) => {
                Cone::Passes(p.iter().map(|c| c.reversed()).collect())
            }
            _ => cy.clone(),
        };
        let cy = stated.read(facing);
        let ask = |a: &Cone<f64>, b: &Cone<f64>| {
            let mut errs = Vec::<Indeterminate>::new();
            a.some_sector(|p| b.some_sector(|q| leaving.corners_meet(p, q, &mut errs)))
        };
        let wide = common(&x, &y) / hair;
        let single = x.on.len() + x.struts.len() == 1 && y.on.len() + y.struts.len() == 1;
        for said in [ask(&cx, &cy), ask(&cy, &cx)] {
            let word = match said {
                Ok(false) if wide > 1.01 => "WRONG none",
                Ok(true) if wide < 0.99 => "WRONG some",
                Ok(false) => "none",
                Ok(true) => "some",
                Err(_) if wide > 20.0 => "unread, though wide",
                Err(_) if wide < 0.5 => "unread, though none",
                Err(_) => "unread, in band",
            };
            *tally.entry(word).or_default() += 1;
            if word.starts_with("WRONG") {
                bad += 1;
                if bad < 12 {
                    println!("{word} {k} single {single} wide {wide}: {x:?} {y:?} {facing:?}");
                }
            }
        }
        // One ray against x.
        let d = match r.n(3) {
            0 => near[r.n(near.len())],
            1 => near[r.n(near.len())] + 40.0 * hair,
            _ => 360.0 * r.f(),
        };
        let (sin, cos) = d.to_radians().sin_cos();
        let line = UnitVec3::squared(Vec3::new(cos, sin, 0.0));
        let probe = Ray {
            side: crate::validate::WedgeSide::along(line, reach),
            runs: Runs::Line(Point3::new(0.0, 0.0, 0.0), line),
            ahead: true,
        };
        let mut errs = Vec::<Indeterminate>::new();
        let said = cx.some_sector(|w| leaving.holds(w, probe, &mut errs));
        let deep =
            x.on.iter()
                .flat_map(|s| [-360.0, 0.0, 360.0].map(|t| (d + t - s.0).min(s.1 - d - t)))
                .fold(f64::NEG_INFINITY, f64::max)
                / hair;
        let on_strut = x
            .struts
            .iter()
            .map(|s| (s - d).abs())
            .fold(f64::INFINITY, f64::min)
            / hair;
        let word = match said {
            Ok(false) if deep > 1.01 && on_strut > 1.01 => "WRONG ray out",
            Ok(false) if deep > 1.01 => "ray along a strut read out",
            Ok(true) if deep < -0.01 => "WRONG ray in",
            Ok(_) => "ray read",
            Err(_) if deep.abs() > 20.0 && on_strut > 20.0 => "ray unread, though clear",
            Err(_) => "ray unread",
        };
        *tally.entry(word).or_default() += 1;
        if word.starts_with("WRONG") {
            bad += 1;
            if bad < 12 {
                println!("{word} {k} d {d} deep {deep}: {x:?}");
            }
        }
    }
    println!("TALLY {tally:?}");
    assert_eq!(bad, 0);
}

/// A drum lies against a slab's side along its own seam, and then along
/// another line of its wall: is the touch where that line ends on the rim in
/// the closure of what the two share?
#[test]
fn rv_a_line_contact_along_a_seam_reaches_the_seams_end() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut wrong = 0;
    for turn in [0.0_f64, 1.0] {
        let (sin, cos) = turn.sin_cos();
        let (run, into) = ((-sin, cos), (cos, sin));
        let at = |t: f64, d: f64| (cos + run.0 * t + into.0 * d, sin + run.1 * t + into.1 * d);
        let section = [at(-1.0, 0.0), at(-1.0, 0.5), at(1.0, 0.5), at(1.0, 0.0)];
        let mut body = crate::test_support_fixtures::prism_z::<f64>(&section, -0.5, 2.0, tol).body;
        let slab: Vec<FaceKey> = body.faces().map(|(f, _)| f).collect();
        let drum = crate::test_support_fixtures::seamed_drum::<f64>(1.0, 1.0, tol);
        crate::instance::graft_disjoint(&mut body, &drum).unwrap();
        let geo = snapshot(&body);
        let q = Point3::new(cos, sin, 0.0);
        let wall = body
            .faces()
            .map(|(f, _)| f)
            .find(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Cylinder { .. })))
            .unwrap();
        let side = slab
            .into_iter()
            .find(|&f| {
                let n = crate::face_normal::face_outward_normal(&body, f)
                    .unwrap()
                    .vec();
                (n.x + cos).abs() + (n.y + sin).abs() < 1e-9
            })
            .unwrap();
        for pair in [(wall, side), (side, wall)] {
            let cells = (EntityId::Face(pair.0), EntityId::Face(pair.1));
            let mut errors = PairFindings::of(cells.0, cells.1);
            let read =
                in_overlap_closure(&body, &geo, pair, cells, Spot::Corner(q), band, &mut errors);
            println!("SEAM turn {turn}: {read:?} {errors:?}");
            wrong += usize::from(read != Some(true));
        }
    }
    assert_eq!(wrong, 0, "readings that miss the end of the contact line");
}
