//! Reviewer probes of PR 11587 on the sphere's lane.
use super::*;

/// A small deterministic stream in `[0, 1)`.
pub(super) struct Rng(pub u64);
impl Rng {
    pub(super) fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        #[allow(clippy::cast_precision_loss)]
        let x = (self.0 >> 11) as f64 / (1u64 << 53) as f64;
        x
    }
}

fn first(face: &RotationalFaceQ, band: Band) -> (Result<crate::props::quad::LaneRun, PropsError>, usize) {
    crate::props::quad::work_spent_by(|| {
        rotational_cut_face_rounds::<f64>(face, band, RoundWindow::first_enclosure(), &mut |_, _| Ok(false))
    })
}

fn why(e: &PropsError) -> String {
    match e {
        PropsError::Escalated { cause, .. } => format!(
            "Escalated({:?},{})", cause.predicate,
            if cause.terminal_sliver { "in band" } else { "straddle" }),
        other => format!("{other:?}").chars().take(40).collect(),
    }
}

/// Claims 1, 4 and 6: one-loop discs, their outsides, and rings in a cap.
#[test]
fn first_readings_hold_closed_forms() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut rng = Rng(11587);
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let (mut worst_rounds, mut worst_spent, mut worst_ms) = (0, 0, 0.0f64);
    let mut read = 0;
    for i in 0..60 {
        let ball = Ball::tilted(Point3::new(rng.next(), -rng.next(), rng.next()), 0.3 + 2.0 * rng.next());
        let about = Point3::new(rng.next(), rng.next(), rng.next());
        let at = (TAU * rng.next(), -1.2 + 2.4 * rng.next());
        let theta = 10f64.powf(-6.0 * rng.next());
        let theta = if i % 4 == 0 { PI - theta } else { theta };
        let mut faces: Vec<(String, bool, Vec<Vec<SphereEdge>>, f64)> = Vec::new();
        for outward in [true, false] {
            for along in [true, false] {
                // Left of the loop under the face's normal.
                let inside = along == outward;
                let area = if inside { ball.cap(theta) } else { ball.sphere_area() - ball.cap(theta) };
                faces.push((format!("disc {theta:e} out {outward} along {along}"), outward,
                    vec![vec![tilted(ball, at, theta, along)]], area));
            }
            // A ring of `small` inside a cap of 0.9, off its centre.
            let small = 10f64.powf(-1.0 - 5.0 * rng.next());
            let ring_at = (at.0 + 0.3 * rng.next(), at.1 * 0.8 + 0.1);
            for hole in [true, false] {
                let l = vec![vec![tilted(ball, at, 0.9, outward)],
                             vec![tilted(ball, ring_at, small, outward != hole)]];
                // A ring wound with its face is no closed form of ours: NaN.
                let area = if hole { ball.cap(0.9) - ball.cap(small) } else { f64::NAN };
                faces.push((format!("ring {small:e} hole {hole} out {outward}"), outward, l, area));
            }
        }
        for (label, outward, loops, area) in faces {
            let face = match sphere_face(ball, outward, &loops, about, Name::Own) {
                Ok(f) => f,
                Err(e) => { *tally.entry(format!("fixture {}", why(&e))).or_default() += 1; continue; }
            };
            let at0 = crate::props::quad::work_spent_by(|| rotational_cut_face_rounds::<f64>(
                &face, band, RoundWindow::at(0), &mut |_, _| Ok(false)));
            let t = std::time::Instant::now();
            let (got, spent) = first(&face, band);
            let ms = t.elapsed().as_secs_f64() * 1e3;
            worst_spent = worst_spent.max(spent);
            worst_ms = worst_ms.max(ms);
            if spent > 300_000 {
                println!("{label}: {} spent {spent} in {ms:.0} ms", match &got { Ok(r) => format!("read, rounds {}", r.rounds), Err(e) => why(e) });
            }
            if matches!(got, Err(PropsError::DegenerateFace)) && i < 12 {
                let entries = face_entries(&face, None).unwrap();
                let p: Vec<f64> = entries.iter().map(|e| e.iter().map(|e| e.length).sum()).collect();
                let told: Vec<f64> = loops.iter().map(|l| l.iter().map(|e| e.arc.length()).sum()).collect();
                println!("{label}: DegenerateFace, r {}, loop lengths bounded {p:?}, true {told:?}, spent {spent}", ball.r);
            }
            match got {
                Ok(run) => {
                    read += 1;
                    worst_rounds = worst_rounds.max(run.rounds);
                    *tally.entry(format!("ok, rounds {:02}", run.rounds)).or_default() += 1;
                    if area.is_nan() {
                        // Measured: a clockwise outer with a same-wound ring.
                        panic!("{i} {label}: a ring wound with its face was read: {run:?}");
                    }
                    let (flux, area) = sphere_truth(ball, outward, &loops, area, about);
                    let near = |x: Interval, t: f64| {
                        let s = 1e-12 * t.abs().max(1.0) ;
                        x.lo() - s <= t && t <= x.hi() + s
                    };
                    assert!(near(run.bounds.flux, flux), "{i} {label}: flux {flux} {run:?}");
                    assert!(near(run.bounds.area, area), "{i} {label}: area {area} {run:?}");
                    assert_eq!(run.spent, spent);
                    // Claim 4: decided at round 0, the same bits and work.
                    if let (Ok(z), zs) = &at0 {
                        assert_eq!((format!("{:?}", z.bounds), z.rounds, z.round, z.next_cost, *zs),
                                   (format!("{:?}", run.bounds), run.rounds, run.round, run.next_cost, spent));
                        assert_eq!(z.end, run.end, "{label}");
                    } else { assert!(run.rounds > 1, "{label}"); }
                }
                Err(e) => { *tally.entry(why(&e)).or_default() += 1; }
            }
        }
    }
    println!("eps {:e} read {read} worst rounds {worst_rounds} spent {worst_spent} ms {worst_ms:.1}", Tol::witness().eps());
    for (k, n) in tally { println!("  {n:5} {k}"); }
}

/// Claims 2 and 6: discs whose mean width is about the band's two edges.
#[test]
fn near_band_discs_are_never_misread() {
    let band = Band::linear(Tol::witness()).unwrap();
    let (eps, k) = (Tol::witness().eps(), Tol::witness().k());
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 0.7);
    let about = Point3::new(0.1, 0.5, -0.2);
    for w in [0.3, 0.9, 0.999, 1.0, 1.001, 1.1, 0.5 * k, 0.9 * k, 0.999 * k, k, 1.001 * k, 1.1 * k, 2.0 * k, 5.0 * k, 20.0 * k] {
        let theta = w * eps / ball.r;
        for (outward, along) in [(true, true), (true, false), (false, true), (false, false)] {
            let loops = [vec![tilted(ball, (1.0, 0.2), theta, along)]];
            let area = if along == outward { ball.cap(theta) } else { ball.sphere_area() - ball.cap(theta) };
            let face = match sphere_face(ball, outward, &loops, about, Name::Own) {
                Ok(f) => f, Err(e) => { println!("w {w} eps: fixture {}", why(&e)); continue; }
            };
            let t = std::time::Instant::now();
            let (got, spent) = first(&face, band);
            let ms = t.elapsed().as_secs_f64() * 1e3;
            let said = match &got { Ok(r) => format!("read, rounds {}", r.rounds), Err(e) => why(e) };
            println!("w {w:8.3} eps inside {:5}: {said} spent {spent} {ms:.0} ms", along == outward);
            if let Ok(r) = got {
                assert!(w >= 0.99 * k, "a disc in the band was sided");
                let (flux, area) = sphere_truth(ball, outward, &loops, area, about);
                let s = 1e-13;
                assert!(r.bounds.area.lo() - s <= area && area <= r.bounds.area.hi() + s);
                assert!(r.bounds.flux.lo() - s <= flux && flux <= r.bounds.flux.hi() + s);
            }
        }
    }
}

/// Claim 2: **a true hole read as wound with its face.** A cap of angular
/// radius 0.9 with one small hole, at many places, asked at each round alone
/// and by the first reading.
#[test]
fn a_true_hole_is_never_called_wound_with_its_face() {
    let band = Band::linear(Tol::witness()).unwrap();
    let ball = Ball::tilted(Point3::new(0.4, -0.2, 0.3), 1.0);
    let about = ball.c;
    let mut rng = Rng(3);
    let (mut wrong, mut n) = (0, 0);
    for i in 0..120 {
        let at = (TAU * rng.next(), -1.0 + 2.0 * rng.next());
        let small = [0.12, 0.02, 1e-2, 1e-3][i % 4];
        let ring_at = (at.0 + 0.4 * rng.next() - 0.2, at.1 + 0.4 * rng.next() - 0.2);
        for outward in [true, false] {
            let loops = [vec![tilted(ball, at, 0.9, outward)], vec![tilted(ball, ring_at, small, !outward)]];
            let Ok(face) = sphere_face(ball, outward, &loops, about, Name::Own) else { continue };
            n += 1;
            let ask = |w| rotational_cut_face_rounds::<f64>(&face, band, w, &mut |_, _| Ok(false));
            let first = ask(RoundWindow::first_enclosure());
            if matches!(first, Err(PropsError::RingWoundWithFace)) {
                wrong += 1;
                if wrong <= 12 {
                    let by_round: Vec<String> = (0..6).map(|k| match ask(RoundWindow::at(k)) {
                        Ok(r) => format!("{k}: holds {}", { let a = ball.cap(0.9) - ball.cap(small); r.bounds.area.lo() - 1e-12 <= a && a <= r.bounds.area.hi() + 1e-12 }),
                        Err(e) => format!("{k}: {}", why(&e)) }).collect();
                    println!("hole {small} at {ring_at:?} in the cap at {at:?}, outward {outward}: {by_round:?}");
                }
            }
        }
    }
    println!("{wrong} of {n} true holes refused as wound with their face");
}

/// PR 11666: **every round's enclosure holds**, the undecided ones included,
/// which only `accept` sees: caps with one, two and three holes, and one-loop faces.
#[test]
fn every_round_that_is_asked_holds() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut rng = Rng(11666);
    let (mut asked, mut whole, mut decided, mut out) = (0, 0, 0, std::collections::BTreeMap::<String, usize>::new());
    for i in 0..240 {
        let ball = Ball::tilted(Point3::new(rng.next(), -rng.next(), rng.next()), 0.3 + 2.0 * rng.next());
        let about = Point3::new(rng.next(), rng.next(), rng.next());
        let at = (TAU * rng.next(), -1.0 + 2.0 * rng.next());
        let outward = i % 2 == 0;
        let holes = i % 4;
        let small = 10f64.powf(-1.0 - 3.0 * rng.next()).min(0.06);
        let mut loops = vec![vec![tilted(ball, at, 0.9, outward)]];
        for h in 0..holes {
            // Apart by more than twice the largest, inside the cap.
            let side = [(-0.25, 0.0), (0.25, 0.0), (0.0, 0.3)][h];
            loops.push(vec![tilted(ball, (at.0 + side.0, at.1 + side.1), small, !outward)]);
        }
        #[allow(clippy::cast_precision_loss)]
        let area = ball.cap(0.9) - holes as f64 * ball.cap(small);
        let Ok(face) = sphere_face(ball, outward, &loops, about, Name::Own) else { continue };
        let (flux, area) = sphere_truth(ball, outward, &loops, area, about);
        let got = rotational_cut_face_rounds::<f64>(&face, band,
            RoundWindow { first: 0, last: 6, budget: crate::props::quad::KERNEL_QUESTION_WORK }, &mut |b, _| {
            asked += 1;
            let s = 1e-11;
            assert!(b.flux.lo() - s <= flux && flux <= b.flux.hi() + s, "{i} holes {holes} {small}: flux {flux} {b:?}");
            assert!(b.area.lo() - s <= area && area <= b.area.hi() + s, "{i} holes {holes} {small}: area {area} {b:?}");
            if b.area.width() > ball.sphere_area() * 0.9 { whole += 1; }
            Ok(false)
        });
        match got { Ok(_) => decided += 1, Err(e) => *out.entry(why(&e)).or_default() += 1 }
        // The first reading alone: a true body is never called wound or degenerate.
        if let (Err(e), _) = first(&face, band) { *out.entry(format!("first {}", why(&e))).or_default() += 1; }
    }
    println!("eps {:e}: {asked} rounds asked, {whole} at a whole sphere's width, {decided} faces read, {out:?}", Tol::witness().eps());
}
