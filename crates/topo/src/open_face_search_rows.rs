//! Review probes of PR 11784 (never merged).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr)]
use super::*;
use geom_core::sym::{SymBudget, with_session};
use geom_core::{Interval, ParamSymbol, Sym};

type S = Sym<Interval>;

fn budget() -> SymBudget {
    SymBudget { max_terms: 256, max_degree: 32 }
}

fn param(id: u64, lo: f64, hi: f64) -> S {
    S::param_over(ParamSymbol::new(id), Interval::from_bounds(lo, hi), lo, hi)
}

/// A disc of radius a quarter about the origin, one vertex on its rim, turned by
/// `turn`: the body is its rim's two faces, and has no line.
fn turned_disc<T: Decide + crate::props::AtRestPolicy>(turn: T) -> (Body<T>, [FaceKey; 2]) {
    use crate::euler::{FaceSurface, MefSite};
    let tol = Tol::witness();
    let (sin, cos) = turn.sin_cos();
    let x = Vec3::new(cos, sin, T::zero());
    let radius = T::from_f64(0.25);
    let mut body = Body::new();
    let sense = geom_brep::FaceSense::ALONG;
    let seed = body.mvfs(Point3::origin() + x * radius, sense).unwrap();
    let plane = geom::Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let circle = || {
        let c = geom::Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(radius),
            x,
        );
        let c = geom_brep::StatedCurve::new(c);
        geom_brep::EdgeCurveSpec::arc_of_circle(c, T::zero(), T::tau()).unwrap()
    };
    let new = |surface| FaceSurface::New { surface, sense };
    let disc = body
        .mef(MefSite::Lone { r#loop: seed.r#loop }, circle(), new(plane.clone()), tol)
        .unwrap();
    body.set_face_surface_unvouched_for_tests(seed.face, new(plane)).unwrap();
    let chart = body.get_face(disc.face).unwrap().surface;
    body.set_edge_curve(disc.edge, circle().at_rest_in_chart(chart, false), tol).unwrap();
    (body, [disc.face, seed.face])
}

/// What the search inside the turned disc says about each way up: how many
/// points its line proposes, whether that left one open, and what the whole
/// search offers.
fn across_disc<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(turn: T) -> Vec<String> {
    let (body, faces) = turned_disc(turn);
    let band = Band::linear(Tol::witness()).unwrap();
    let mut out = Vec::new();
    for face in faces {
        for up in [Vec3::unit_z(), -Vec3::unit_z()] {
            let a = across_edges(&body, face, up, band).unwrap();
            let all = face_interior_point(&body, face, up, band).map(|o| (o.at.is_some(), o.open));
            out.push(format!("{}/{}/{:?}", a.points.len(), a.open, all.ok()));
        }
    }
    out
}

/// Claim 1: a wide turn makes both meetings of the disc's line not finite.
#[test]
fn ofs_a_disc_turned_over_a_wide_box() {
    for half in [0.0, 0.01, 0.1, 0.3, 0.5, 0.75, 0.8, 1.0, 1.5] {
        let point = std::panic::catch_unwind(|| across_disc::<f64>(half));
        let sym = std::panic::catch_unwind(|| {
            with_session(budget(), || across_disc(param(1, -half, half))).0
        });
        eprintln!("OFS disc half={half}: f64 {:?} Sym {:?}", point.ok(), sym.ok());
    }
}

/// Claim 5: every order of up to four faces, each an offer of every kind, at a
/// point and over a box: one answer, and one count of names left.
#[test]
fn ofs_every_order_reads_alike() {
    fn read<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
        faces: &[(Option<f64>, bool)],
    ) -> (&'static str, usize) {
        let keys = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let keys = keys.faces.keys().collect::<Vec<_>>();
        let mut offers = faces.iter().map(|&(at, open)| Offered {
            at: at.map(|z| Point3::new(T::zero(), T::zero(), T::from_f64(z))),
            open,
        });
        let log = k_stats::Bracket::open();
        let read = agree_cells::<T, _, LadderRefusal>(
            keys[..faces.len()].iter().map(|&f| Cell::Face(f)).collect(),
            |_| Ok(offers.next().unwrap()),
            |q| {
                let band = Band::linear(Tol::witness()).unwrap();
                let row = crate::rows::TestRead::RayWalkOn;
                Ok(match k_stats::decide(row, Margin::of(q.z), band).unwrap() {
                    Sign::Zero => Witness::On,
                    side => Witness::Side(side),
                })
            },
            |a, b| a == b,
        );
        let left = log.finish();
        let names = left.marks.iter().filter(|m| {
            matches!(m.item, k_stats::MarkItem::Named(CandidateRead::Unread, _))
        });
        let said = match read.unwrap() {
            Agreed::Side(Sign::Positive) => "up",
            Agreed::Side(_) => "down",
            Agreed::Disagree { .. } => "crosses",
            Agreed::Undecided => "undecided",
        };
        (said, names.count())
    }
    let kinds: Vec<(Option<f64>, bool)> = [None, Some(1.0), Some(-1.0), Some(0.0)]
        .into_iter()
        .flat_map(|at| [(at, false), (at, true)])
        .collect();
    let mut seen: std::collections::BTreeMap<Vec<usize>, [(&str, usize); 2]> = Default::default();
    let (mut answers, mut names, mut wrong) = (0, 0, 0);
    for n in 1..=4_u32 {
        for code in 0..8_usize.pow(n) {
            let picks: Vec<usize> = (0..n).map(|i| code / 8_usize.pow(i) % 8).collect();
            let faces: Vec<_> = picks.iter().map(|&k| kinds[k]).collect();
            let got = [read::<f64>(&faces), read::<Interval>(&faces)];
            let any = |z: f64| faces.iter().any(|f| f.0 == Some(z));
            let open = faces.iter().any(|f| f.1);
            let side = match (any(1.0), any(-1.0)) {
                (true, true) => "crosses",
                (true, false) => "up",
                (false, true) => "down",
                (false, false) => "undecided",
            };
            let boxed = if open && side != "crosses" { "undecided" } else { side };
            wrong += usize::from(got[0].0 != side) + usize::from(got[1].0 != boxed);
            let mut key = picks.clone();
            key.sort_unstable();
            let first = *seen.entry(key).or_insert(got);
            answers += usize::from([first[0].0, first[1].0] != [got[0].0, got[1].0]);
            names += usize::from(first != got);
        }
    }
    eprintln!("OFS orders: wrong {wrong}, answers that move {answers}, names that move {names}");
    assert_eq!((wrong, answers, names), (0, 0, 0));
}

/// Claim 1: a face that offers no point with nothing open over a box offers
/// none at its members; and one that offers a point does at each.
#[test]
fn ofs_a_search_closed_over_a_box_is_closed_at_its_members() {
    fn body<T: Decide + crate::props::AtRestPolicy>(
        corners: &[(f64, f64)],
        lean: [f64; 4],
        [p, turn]: [T; 2],
    ) -> Body<T> {
        let (sin, cos) = turn.sin_cos();
        let mut body = Body::new();
        crate::test_support_fixtures::prism_ops(
            &mut body,
            corners,
            (0.0, 0.5),
            |x, y, z| {
                let k = corners.iter().position(|&c| c == (x, y)).unwrap();
                let y = T::from_f64(y) + p * T::from_f64(lean[k % 4]);
                let x = T::from_f64(x);
                Point3::new(x * cos - y * sin, x * sin + y * cos, T::from_f64(z))
            },
            crate::test_support_fixtures::FaceGeometry::Certified,
            Tol::witness(),
        );
        body
    }
    fn offers<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
        body: &Body<T>,
    ) -> Vec<Option<(bool, bool)>> {
        let band = Band::linear(Tol::witness()).unwrap();
        (body.faces.keys())
            .map(|f| planar_interior_point(body, f, band).ok().map(|o| (o.at.is_some(), o.open)))
            .collect()
    }
    let seed = std::env::var("OFS_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(11784_u64);
    let mut state = seed;
    let mut draw = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1_u64 << 53) as f64
    };
    let top = Band::linear(Tol::witness()).unwrap().escalate();
    let (mut built, mut closed_none, mut closed_some, mut opened, mut bad) = (0, 0, 0, 0, 0);
    let start = std::time::Instant::now();
    std::panic::set_hook(Box::new(|_| {}));
    let mut tried = 0;
    while start.elapsed().as_secs() < 40 {
        tried += 1;
        let wide = top * [0.05, 0.5, 1.2, 2.5, 8.0, 1e6][(draw() * 6.0) as usize];
        let corners = [(0.0, 0.0), (1.0, wide * draw()), (1.0, wide * (1.0 + draw())), (0.0, wide)];
        let lean = [0; 4].map(|_| wide * (draw() - 0.5));
        let half = [1e-3, 0.1, 0.9][(draw() * 3.0) as usize];
        let turned = [0.0, 1e-9, 1e-3, 0.4][(draw() * 4.0) as usize];
        let boxed = std::panic::catch_unwind(|| {
            with_session(budget(), || {
                offers(&body::<S>(&corners, lean, [param(1, -half, half), param(2, -turned, turned)]))
            })
            .0
        });
        let Ok(boxed) = boxed else { continue };
        built += 1;
        for o in boxed.iter().flatten() {
            match o {
                (_, true) => opened += 1,
                (false, false) => closed_none += 1,
                (true, false) => closed_some += 1,
            }
        }
        for _ in 0..6 {
            let at = [half, turned].map(|h| h * (2.0 * draw() - 1.0));
            let Ok(member) =
                std::panic::catch_unwind(|| offers(&body::<f64>(&corners, lean, at)))
            else {
                continue;
            };
            for (b, m) in boxed.iter().zip(&member) {
                if let (Some((had, false)), Some((has, _))) = (b, m)
                    && had != has
                {
                    bad += 1;
                    if bad < 5 {
                        eprintln!("OFS closed {b:?} member {m:?} {corners:?} {lean:?} {half} {turned} {at:?}");
                    }
                }
            }
        }
    }
    let _ = std::panic::take_hook();
    eprintln!(
        "OFS closed: seed {seed}, tried {tried}, built {built}, faces open {opened}, \
         closed none {closed_none}, closed some {closed_some}, members that differ {bad}"
    );
}

/// Claim 2: a strip six tenths of the band wide, each candidate of which stands
/// in band at every member, beside a wall that reads a side. What the ladder
/// says, and of the escalations it leaves how many no split may decide.
#[test]
fn ofs_a_search_in_band_throughout_beside_a_face_that_answers() {
    fn read<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
        at: impl Fn(f64) -> T,
    ) -> (String, usize, usize) {
        let band = Band::linear(Tol::witness()).unwrap();
        let wide = 1.2 * band.escalate();
        let mut body = Body::new();
        let ops = crate::test_support_fixtures::prism_ops(
            &mut body,
            &[(0.0, 0.0), (1.0, 0.0), (1.0, wide), (0.0, wide)],
            (0.0, 0.5),
            |x, y, z| Point3::new(T::from_f64(x), at(y), T::from_f64(z)),
            crate::test_support_fixtures::FaceGeometry::Certified,
            Tol::witness(),
        );
        let top = ops.seed.face;
        let wall = (body.faces().map(|(f, _)| f))
            .find(|&f| {
                let n = face_plane(&body, f).unwrap().normal;
                let row = crate::rows::TestRead::RayWalkOn;
                f != top && k_stats::decide(row, Margin::of(n.y), band) == Ok(Sign::Negative)
            })
            .unwrap();
        let log = k_stats::Bracket::open();
        let mut n = 0;
        let said = ladder_agreeing::<T, _, LadderRefusal>(
            &body,
            &[top, wall],
            band,
            |_| {
                // Each vertex and each edge of the two faces lies on the other shell.
                n += 1;
                Ok(if n <= 6 + 7 { Witness::On } else { Witness::Side(()) })
            },
            |(), ()| true,
        );
        let left = log.finish().escalations;
        let last = left.iter().filter(|e| e.source.terminal_sliver).count();
        (format!("{:?}", said.unwrap()), left.len(), last)
    }
    eprintln!("OFS strip f64 {:?}", read::<f64>(|y| y));
    for half in [0.0, 1e-13, 1e-11] {
        let over = |y: f64| Interval::from_bounds(y - half, y + half);
        let got = std::panic::catch_unwind(|| read::<Interval>(over));
        eprintln!("OFS strip Interval ±{half:e} {:?}", got.ok());
    }
}
