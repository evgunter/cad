//! **A boxed ray that answers takes its members' decisions**: rays about
//! the edges of straight and curved bodies, over boxes whose ends lie on
//! both sides of ε and of K·ε.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::Bracket;
use geom_core::{Band, Decide, Interval, Point2, Point3, Real, Sign, Tol, Vec3};
use sweep::test_support::prism;
use topo::Body;

type Poly = Vec<(f64, f64)>;

/// Straight prisms: a slab, a reflex body, needles whose tip is narrower
/// than the band where the frames near it are aimed, and slivers of
/// walls a few ε thick.
fn polys(eps: f64) -> Vec<(String, Poly, f64)> {
    let mut out: Vec<(String, Poly, f64)> = vec![
        (
            "slab".into(),
            vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            1.0,
        ),
        (
            "L".into(),
            vec![
                (0.0, 0.0),
                (1.0, 0.0),
                (1.0, 0.4),
                (0.4, 0.4),
                (0.4, 1.0),
                (0.0, 1.0),
            ],
            0.7,
        ),
    ];
    for half in [300.0, 3000.0, 1e5] {
        let a = half * eps;
        out.push((
            format!("needle {half}"),
            vec![(0.0, 0.0), (1.0, -a), (1.0, a)],
            0.5,
        ));
    }
    for t in [12.0, 14.0, 25.0] {
        let t = t * eps;
        out.push((
            format!("plate {:.0}e", t / eps),
            vec![(0.0, 0.0), (1.0, 0.0), (1.0, t), (0.0, t)],
            0.5,
        ));
        out.push((
            format!("lid {:.0}e", t / eps),
            vec![(0.0, 0.0), (1.0, 0.0), (1.0, 0.6), (0.0, 0.6)],
            t,
        ));
    }
    out
}

/// What a body's boxes came to: how many were cast, answered, and answered
/// with nothing left open; and of the members of those that answered, how
/// many answer another side, leave another record, or have no body.
///
/// A member that refuses is counted beside a box with nothing open, and not
/// beside one that left an escalation: such a box certifies nothing, so its
/// members owe it no answer. One on the other side is counted beside either,
/// since the box did return a side.
#[derive(Default)]
struct Tally {
    boxes: usize,
    answered: usize,
    clean: usize,
    side: usize,
    record: usize,
    unbuilt: usize,
}

fn build<T: Decide + topo::AtRestPolicy>(poly: &Poly, h: T, tol: Tol) -> Option<Body<T>> {
    let c = T::from_f64;
    let v: Vec<_> = poly
        .iter()
        .map(|&(x, y)| (Point2::new(c(x), c(y)), c(0.0)))
        .collect();
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| prism(v, h, tol))).ok()
}

fn side(r: &str) -> Option<bool> {
    if r.contains("Side(In)") {
        Some(true)
    } else if r.contains("Side(Out)") {
        Some(false)
    } else {
        None
    }
}

type Log = (
    Option<bool>,
    Vec<(geom_core::Predicate, Sign)>,
    usize,
    String,
);

fn read<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: topo::FaceKey,
    p: Point3<T>,
    n: Vec3<T>,
    band: Band,
) -> Log {
    let frame = Bracket::open();
    let r = topo::test_support::ray_at(body, face, p, n, band);
    let log = frame.finish();
    (
        side(&r),
        log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect(),
        log.escalations.len(),
        r,
    )
}

/// **A box whose ray answers holds no member that answers otherwise**,
/// over the aim's distance from an edge, and over the body's height, at
/// ranges on both sides of ε and of K·ε. Where the box answers with no
/// escalation on its record, its members' records are its own.
#[test]
fn review_a_box_that_answers_holds_its_members() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = tol.eps();
    let polys = polys(eps);
    let seed = std::env::var("REVIEW_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1u64);
    let draws: usize = std::env::var("REVIEW_DRAWS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(400);
    let results: Vec<(String, [usize; 6], Vec<String>)> = std::thread::scope(|s| {
        let jobs: Vec<_> = polys
            .iter()
            .enumerate()
            .map(|(which, (name, poly, h))| {
                s.spawn(move || {
                    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (which as u64 + 77);
                    let mut rnd = move || {
                        x ^= x << 13;
                        x ^= x >> 7;
                        x ^= x << 17;
                        (x >> 11) as f64 / (1u64 << 53) as f64
                    };
                    let iv = <Interval as Real>::from_f64;
                    let (mut tally, mut bad) = (Tally::default(), Vec::new());
                    let Some(at) = build::<f64>(poly, *h, tol) else {
                        return (format!("{name} (refused at f64)"), tally, bad);
                    };
                    let Some(boxed) = build::<Interval>(poly, iv(*h), tol) else {
                        return (format!("{name} (refused at Interval)"), tally, bad);
                    };
                    for d in 0..draws {
                        let f = &topo::test_support::edge_frames(
                            &at,
                            &[if rnd() < 0.6 { 0.03 * rnd() * rnd() } else { rnd() }],
                            band,
                        );
                        let f = &f[(rnd() * f.len() as f64) as usize];
                        // Ends about the band's edges, in ε.
                        let mut end = || {
                            let e = [0.0, 1.0, 5.0, 10.0, 13.0, 18.0][(rnd() * 6.0) as usize];
                            let e = e + (rnd() - 0.5) * 2.0;
                            if rnd() < 0.5 { -e } else { e }
                        };
                        let (a, b) = (end(), end());
                        let (lo, hi) = (a.min(b) * eps, a.max(b) * eps);
                        let n = match d % 3 {
                            0 => f.normal,
                            1 => f.into,
                            _ => (f.normal + f.into * (rnd() - 0.5)).normalize(),
                        };
                        // The aim moves off the edge, or the body's height does.
                        let tall = d % 4 == 3;
                        let k = |v: Vec3<f64>| Vec3::new(iv(v.x), iv(v.y), iv(v.z));
                        let p = |o: f64| f.point + f.into * o;
                        let w = Interval::from_bounds(lo, hi);
                        let moved;
                        let (body, aim) = if tall {
                            let Some(b) = build::<Interval>(poly, iv(*h) + w, tol) else { continue };
                            moved = b;
                            let q = p(0.0);
                            (&moved, Point3::new(iv(q.x), iv(q.y), iv(q.z)))
                        } else {
                            let q = f.point;
                            (&boxed, Point3::new(iv(q.x), iv(q.y), iv(q.z)) + k(f.into) * w)
                        };
                        let of_box = read(body, f.face, aim, k(n), band);
                        tally.boxes += 1;
                        let Some(said) = of_box.0 else { continue };
                        tally.answered += 1;
                        let clean = of_box.2 == 0;
                        tally.clean += usize::from(clean);
                        for g in [0.0, 1.0, 0.5, 0.07, 0.31, 0.77, 0.93] {
                            let o = lo + g * (hi - lo);
                            let member = if tall {
                                let Some(b) = build::<f64>(poly, h + o, tol) else {
                                    tally.unbuilt += 1;
                                    continue;
                                };
                                read(&b, f.face, p(0.0), n, band)
                            } else {
                                read(&at, f.face, p(o), n, band)
                            };
                            let what = format!(
                                "{name} tall {tall} [{:.3},{:.3}]ε at {:.3}ε n {n:?} p {:?}",
                                lo / eps, hi / eps, o / eps, f.point
                            );
                            // A member that reads nothing on this ray is
                            // no other answer; a certificate asks more.
                            if member.0 == Some(!said) || (clean && member.0 != Some(said)) {
                                tally.side += 1;
                                bad.push(format!("SIDE clean={clean} {what}: box {said} member {}", member.3));
                            } else if clean && (member.1 != of_box.1 || member.2 != 0) {
                                tally.record += 1;
                                if bad.len() < 40 {
                                    let first = member.1.iter().zip(&of_box.1).position(|(a, b)| a != b);
                                    bad.push(format!(
                                        "RECORD {what}: member {} verdicts {} esc, box {}; first at {first:?} {:?}",
                                        member.1.len(), member.2, of_box.1.len(),
                                        first.map(|i| (member.1[i], of_box.1[i]))
                                    ));
                                }
                            }
                        }
                    }
                    (name.clone(), tally, bad)
                })
            })
            .collect();
        jobs.into_iter().map(|j| j.join().unwrap()).collect()
    });
    let (mut wrong, mut skipped) = (0, 0);
    for (name, tally, bad) in &results {
        let Tally {
            boxes,
            answered,
            clean,
            side,
            record,
            unbuilt,
        } = tally;
        println!(
            "{name}: {boxes} boxes, {answered} answered, {clean} with no escalation, {side} members of another side, {record} of another record, {unbuilt} that do not build"
        );
        for b in bad.iter().take(6) {
            println!("   {b}");
        }
        wrong += side + record;
        skipped += unbuilt;
    }
    assert_eq!(wrong, 0, "a member of an answering box answers otherwise");
    assert_eq!(skipped, 0, "a member of an answering box does not build");
}

fn lifted<T: Real>(p: [f64; 3]) -> [T; 3] {
    p.map(T::from_f64)
}

/// The curved bodies at `T`, their parameters exact.
fn curved_at<T: Decide + topo::AtRestPolicy>(which: usize, tol: Tol) -> Option<Body<T>> {
    let c = T::from_f64;
    let v = |x: f64, y: f64, b: f64| (Point2::new(c(x), c(y)), c(b));
    let quarter = (core::f64::consts::PI / 8.0).tan();
    let eps = tol.eps();
    let (verts, h) = match which {
        0 => (vec![v(0.5, 0.0, 1.0), v(-0.5, 0.0, 1.0)], 1.0),
        1 => (vec![v(0.5, 0.0, 1.0), v(-0.5, 0.0, 1.0)], 14.0 * eps),
        2 => (vec![v(0.5, 0.0, 1.0), v(-0.5, 0.0, 0.0)], 1.0),
        3 => (
            vec![
                v(0.0, 0.0, 0.0),
                v(1.0, 0.0, 0.0),
                v(1.0, 0.8, quarter),
                v(0.8, 1.0, 0.0),
                v(0.0, 1.0, 0.0),
            ],
            1.0,
        ),
        _ => (
            vec![
                v(0.0, 0.0, 0.0),
                v(1.0, 0.0, 0.0),
                v(1.0, 1.0, -0.4),
                v(0.0, 1.0, 0.0),
            ],
            0.7,
        ),
    };
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| prism(verts, c(h), tol))).ok()
}

/// [`review_a_box_that_answers_holds_its_members`] for curved bodies, and
/// for straight ones at the symbolic scalar: the aim alone moves.
#[test]
fn review_a_box_that_answers_holds_its_members_curved_and_symbolic() {
    use geom_core::{ParamSymbol, Sym, SymBudget, SymRules};
    type Boxed = Sym<Interval>;
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = tol.eps();
    let draws: usize = std::env::var("REVIEW_DRAWS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(200);
    let polys = polys(eps);
    let mut wrong = 0;
    let lines: Vec<(String, [usize; 5], Vec<String>)> = std::thread::scope(|s| {
        let jobs: Vec<_> = (0..5 + polys.len())
            .map(|which| {
                let polys = &polys;
                s.spawn(move || {
                    let mut x = 0x9E37_79B9_7F4A_7C15u64 ^ (which as u64 * 7919 + 13);
                    let mut rnd = move || {
                        x ^= x << 13;
                        x ^= x >> 7;
                        x ^= x << 17;
                        (x >> 11) as f64 / (1u64 << 53) as f64
                    };
                    let (mut tally, mut bad) = (Tally::default(), Vec::new());
                    let name = if which < 5 {
                        format!("curved {which}")
                    } else {
                        format!("sym {}", polys[which - 5].0)
                    };
                    let at = if which < 5 {
                        curved_at::<f64>(which, tol)
                    } else {
                        build(&polys[which - 5].1, polys[which - 5].2, tol)
                    };
                    let Some(at) = at else {
                        return (format!("{name} refused at f64"), tally, bad);
                    };
                    let boxed = if which < 5 {
                        curved_at::<Interval>(which, tol)
                    } else {
                        None
                    };
                    if which < 5 && boxed.is_none() {
                        return (format!("{name} refused at Interval"), tally, bad);
                    }
                    for d in 0..draws {
                        let fr = topo::test_support::edge_frames(
                            &at,
                            &[if rnd() < 0.5 {
                                0.03 * rnd() * rnd()
                            } else {
                                rnd()
                            }],
                            band,
                        );
                        let f = &fr[(rnd() * fr.len() as f64) as usize];
                        let mut end = || {
                            let e = [0.0, 1.0, 5.0, 10.0, 13.0, 18.0][(rnd() * 6.0) as usize]
                                + (rnd() - 0.5) * 2.0;
                            if rnd() < 0.5 { -e } else { e }
                        };
                        let (a, b) = (end(), end());
                        let (lo, hi) = (a.min(b) * eps, a.max(b) * eps);
                        let n = match d % 3 {
                            0 => f.normal,
                            1 => f.into,
                            _ => (f.normal + f.into * (rnd() - 0.5)).normalize(),
                        };
                        let (q, i) = (f.point, f.into);
                        let of_box = if let Some(boxed) = &boxed {
                            let [x, y, z] = lifted::<Interval>([q.x, q.y, q.z]);
                            let [a, b, c] = lifted::<Interval>([i.x, i.y, i.z]);
                            let [l, m, k] = lifted::<Interval>([n.x, n.y, n.z]);
                            read(
                                boxed,
                                f.face,
                                Point3::new(x, y, z)
                                    + Vec3::new(a, b, c) * Interval::from_bounds(lo, hi),
                                Vec3::new(l, m, k),
                                band,
                            )
                        } else {
                            let (_, poly, h) = &polys[which - 5];
                            let budget = SymBudget {
                                max_terms: 64,
                                max_degree: 8,
                            };
                            let got = geom_core::sym::with_session_rules(
                                budget,
                                SymRules::shipped(),
                                || {
                                    let w = Sym::param_over(
                                        ParamSymbol::new(test_utils::symbol_id("review_aim")),
                                        Interval::from_bounds(lo, hi),
                                        lo,
                                        hi,
                                    );
                                    let body = build::<Boxed>(poly, Boxed::from_f64(*h), tol)?;
                                    let [x, y, z] = lifted::<Boxed>([q.x, q.y, q.z]);
                                    let [a, b, c] = lifted::<Boxed>([i.x, i.y, i.z]);
                                    let [l, m, k] = lifted::<Boxed>([n.x, n.y, n.z]);
                                    Some(read(
                                        &body,
                                        f.face,
                                        Point3::new(x, y, z) + Vec3::new(a, b, c) * w,
                                        Vec3::new(l, m, k),
                                        band,
                                    ))
                                },
                            )
                            .0;
                            let Some(got) = got else {
                                return (format!("{name} refused at Sym"), tally, bad);
                            };
                            got
                        };
                        tally.boxes += 1;
                        let Some(said) = of_box.0 else { continue };
                        tally.answered += 1;
                        let clean = of_box.2 == 0;
                        tally.clean += usize::from(clean);
                        for g in [0.0, 1.0, 0.5, 0.07, 0.31, 0.77, 0.93] {
                            let o = lo + g * (hi - lo);
                            let member = read(&at, f.face, q + i * o, n, band);
                            let what = format!(
                                "{name} {} [{:.3},{:.3}]e at {:.3}e",
                                f.label,
                                lo / eps,
                                hi / eps,
                                o / eps
                            );
                            if member.0 == Some(!said) || (clean && member.0 != Some(said)) {
                                tally.side += 1;
                                bad.push(format!(
                                    "SIDE clean={clean} {what}: box {said} member {}",
                                    member.3
                                ));
                            } else if clean && (member.1 != of_box.1 || member.2 != 0) {
                                tally.record += 1;
                                let first =
                                    member.1.iter().zip(&of_box.1).position(|(a, b)| a != b);
                                bad.push(format!(
                                    "RECORD {what}: member {}+{} box {} first {first:?} {:?}",
                                    member.1.len(),
                                    member.2,
                                    of_box.1.len(),
                                    first.map(|i| (member.1[i], of_box.1[i]))
                                ));
                            }
                        }
                    }
                    (name, tally, bad)
                })
            })
            .collect();
        jobs.into_iter().map(|j| j.join().unwrap()).collect()
    });
    for (name, tally, bad) in &lines {
        let Tally {
            boxes,
            answered,
            clean,
            side,
            record,
            ..
        } = tally;
        println!(
            "{name}: {boxes} boxes, {answered} answered, {clean} with no escalation, {side} members of another side, {record} of another record"
        );
        for b in bad.iter().take(5) {
            println!("   {b}");
        }
        wrong += side + record;
    }
    assert_eq!(wrong, 0, "a member of an answering box answers otherwise");
}
