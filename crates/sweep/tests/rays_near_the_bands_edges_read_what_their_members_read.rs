//! **Rays that pass edges, vertices and wedges at both edges of the band**
//! (`topo`'s `solid_contain`, DESIGN `[verdicts]`), over boxes: a reading
//! that holds no undecided reading gives the side that each member reads.
//! Written as the probes of PR 10504's review.
//!
//! **The boxed rows have little power over the edge's gap**: with a gap
//! across K·ε read as the edge met, more boxes read whole and no row goes
//! red, since these rays read the one side either way. `topo`'s
//! `a_ray_beside_a_moving_silhouette_edge_is_set_aside_at_it` is what goes
//! red there. The comparison of two heads at `f64` is
//! [`dump_the_readings_at_f64`].
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]

use core::f64::consts::{PI, TAU};
use std::collections::BTreeMap;
use std::fmt::Write as _;

use geom_core::k_stats::Bracket;
use geom_core::{
    Band, Decide, Interval, ParamSymbol, Point2, Point3, Real, Sym, SymBudget, Tol, Vec3,
};
use sweep::Revolution;
use sweep::test_support::{
    bored_block_of_arcs, boss_of_arcs, disc_of_arcs, hemisphere_on_flat_base, prism,
    revolved_about_y,
};
use test_utils::fuzz::Rng;
use topo::Body;

type Boxed = Sym<Interval>;

/// A prism over straight sides, at any scalar.
fn poly<T: Decide + topo::AtRestPolicy>(pts: &[(f64, f64)], h: T, tol: Tol) -> Body<T> {
    prism(
        pts.iter()
            .map(|&(x, y)| (Point2::new(T::from_f64(x), T::from_f64(y)), T::zero()))
            .collect(),
        h,
        tol,
    )
}

/// A cylinder of radius `r` and height `h`, the circle verb's.
fn disc<T: Decide + topo::AtRestPolicy>(r: T, h: T, tol: Tol) -> Body<T> {
    let z = T::zero();
    let circle = profile::circle(Point2::new(z, z), r, tol).expect("a circle");
    let profile =
        profile::ConstructedProfile::new(profile::SketchPlane::<T>::xy(), vec![circle.into()])
            .validate(tol)
            .expect("a profile");
    let extrusion = sweep::Extrusion::straight(h, sweep::ExtrudeSide::Along);
    // Before its finish, which over some of these boxes reads no side.
    sweep::test_support::extrude_construction(&profile, extrusion, tol)
        .expect("a disc")
        .body
}

const SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
const ELL: [(f64, f64); 6] = [
    (0.0, 0.0),
    (1.0, 0.0),
    (1.0, 0.4),
    (0.4, 0.4),
    (0.4, 1.0),
    (0.0, 1.0),
];
const SKEW: [(f64, f64); 4] = [(0.0, 0.0), (1.3, 0.2), (0.9, 0.8), (-0.2, 0.7)];
/// A sliver triangle: a wedge near its tip, wherever a ray crosses it
/// there.
const TIP: [(f64, f64); 3] = [(0.0, 0.0), (1.0, -0.02), (1.0, 0.02)];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Square,
    Ell,
    Skew,
    Tip,
    /// A plate a few bands thick.
    Thin(f64),
    DiscHeight,
    DiscRadius,
}

impl Kind {
    /// The body at parameter `p`.
    fn build<T: Decide + topo::AtRestPolicy>(self, p: T, tol: Tol) -> Body<T> {
        match self {
            Self::Square => poly(&SQUARE, p, tol),
            Self::Ell => poly(&ELL, p, tol),
            Self::Skew => poly(&SKEW, p, tol),
            Self::Tip => poly(&TIP, p, tol),
            Self::Thin(_) => poly(&SQUARE, p, tol),
            Self::DiscHeight => disc(T::from_f64(0.7), p, tol),
            Self::DiscRadius => disc(p, T::one(), tol),
        }
    }

    fn middle(self) -> f64 {
        match self {
            Self::Thin(k) => k * Tol::witness().eps(),
            Self::DiscRadius => 0.7,
            _ => 1.0,
        }
    }
}

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the run's band")
}

fn v3<T: Real>(p: [f64; 3]) -> Vec3<T> {
    Vec3::new(T::from_f64(p[0]), T::from_f64(p[1]), T::from_f64(p[2]))
}

/// One ray's reading, and how many undecided readings it left.
fn read<T: Decide + topo::AtRestPolicy + geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: usize,
    aim: Point3<T>,
    normal: [f64; 3],
) -> (String, Vec<String>) {
    let face = body.faces().nth(face).expect("a face").0;
    let frame = Bracket::open();
    let says = topo::test_support::ray_at(body, face, aim, v3(normal), band());
    let left = frame
        .finish()
        .escalations
        .iter()
        .map(|e| format!("{:?}", e.source.predicate))
        .collect();
    (says, left)
}

fn unit(rng: &mut Rng) -> [f64; 3] {
    loop {
        let v = [
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        ];
        let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if n > 0.05 && n < 1.0 {
            return [v[0] / n, v[1] / n, v[2] / n];
        }
    }
}

fn side(r: &str) -> Option<&'static str> {
    ["Side(Out)", "Side(In)"]
        .into_iter()
        .find(|s| r.contains(s))
}

/// Where the parameter's box and the aim's slide are drawn: ends about
/// both edges of the band, in ε.
fn span(rng: &mut Rng) -> (f64, f64) {
    const ENDS: [f64; 13] = [
        0.0, 0.4, 0.99, 1.01, 2.0, 5.0, 9.0, 9.9, 10.1, 11.0, 15.0, 25.0, 60.0,
    ];
    let a = ENDS[rng.below(ENDS.len())] * if rng.below(2) == 0 { 1.0 } else { -1.0 };
    let b = match rng.below(6) {
        0 => a,
        // Far past the band, up to a third of a metre: members that meet the
        // edge beside members that pass it at any distance.
        2 | 3 => {
            rng.log_uniform(100.0, 0.3 / Tol::witness().eps())
                * if rng.below(2) == 0 { 1.0 } else { -1.0 }
        }
        1 => a + rng.log_uniform(0.05, 3.0),
        _ => ENDS[rng.below(ENDS.len())] * if rng.below(3) == 0 { -1.0 } else { 1.0 },
    };
    (a.min(b), a.max(b))
}

/// One draw: a body whose parameter spans a box, and a ray whose aim
/// slides over another beside one of the body's edges.
struct Draw {
    kind: Kind,
    param: (f64, f64),
    base: [f64; 3],
    slide: [f64; 3],
    by: (f64, f64),
    normal: [f64; 3],
}

fn draw(rng: &mut Rng, kind: Kind, frames: &[topo::test_support::EdgeFrame]) -> Draw {
    let eps = Tol::witness().eps();
    let f = &frames[rng.below(frames.len())];
    let p = [f.point.x, f.point.y, f.point.z];
    let along =
        |v: [f64; 3], k: f64, p: [f64; 3]| [p[0] + v[0] * k, p[1] + v[1] * k, p[2] + v[2] * k];
    let slide = match rng.below(3) {
        0 => [f.into.x, f.into.y, f.into.z],
        1 => [f.normal.x, f.normal.y, f.normal.z],
        _ => unit(rng),
    };
    let normal = match rng.below(4) {
        0 => [f.normal.x, f.normal.y, f.normal.z],
        _ => unit(rng),
    };
    let still = rng.range(-12.0, 12.0) * eps * f64::from(u8::from(rng.below(3) == 0));
    let (a, b) = span(rng);
    let (c, d) = span(rng);
    let m = kind.middle();
    let (param, by) = match rng.below(3) {
        0 => ((m, m), (a * eps, b * eps)),
        1 => ((m + a * eps, m + b * eps), (c * eps, c * eps)),
        _ => ((m + a * eps, m + b * eps), (c * eps, d * eps)),
    };
    let param = match kind {
        Kind::Thin(_) => (m, m),
        _ => param,
    };
    Draw {
        kind,
        param,
        base: along(unit(rng), still, p),
        slide,
        by,
        normal,
    }
}

impl Draw {
    fn boxed(&self, face: usize) -> (String, Vec<String>) {
        let axis = |name: &str, (lo, hi): (f64, f64)| {
            if lo == hi {
                Boxed::from_f64(lo)
            } else {
                Sym::param_over(
                    ParamSymbol::new(test_utils::symbol_id(name)),
                    Interval::from_bounds(lo, hi),
                    lo,
                    hi,
                )
            }
        };
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 32,
        };
        geom_core::sym::with_session(budget, || {
            let body = self
                .kind
                .build::<Boxed>(axis("the_bodys_length", self.param), Tol::witness());
            let aim = Point3::origin()
                + v3::<Boxed>(self.base)
                + v3::<Boxed>(self.slide) * axis("the_aims_slide", self.by);
            read(&body, face, aim, self.normal)
        })
        .0
    }

    fn member(&self, face: usize, u: f64, w: f64) -> (String, Vec<String>) {
        let at = |(lo, hi): (f64, f64), u: f64| if u == 1.0 { hi } else { lo + u * (hi - lo) };
        let body = self.kind.build::<f64>(at(self.param, u), Tol::witness());
        let k = at(self.by, w);
        let aim = Point3::new(
            self.base[0] + self.slide[0] * k,
            self.base[1] + self.slide[1] * k,
            self.base[2] + self.slide[2] * k,
        );
        read(&body, face, aim, self.normal)
    }
}

/// **A box read with nothing undecided is read on its members' side**, and
/// by each of them: a member whose ray is set aside fails the row as one
/// that reads the other side does.
/// Every body is a solid, read from outside, and at band scale either
/// reading of an edge gives the one side, so the boxes that reach far past
/// the band are what can go red.
fn read_as_its_members_are(kind: Kind) {
    let mut rng = test_utils::fuzz::start(&format!("rays_near_the_bands_edges {kind:?}"));
    let replay = test_utils::fuzz::replay();
    let mut tally = BTreeMap::<String, usize>::new();
    let (mut wrong, mut unread) = (Vec::new(), Vec::new());
    let mid = kind.build::<f64>(kind.middle(), Tol::witness());
    // The ends too, where a vertex lies on the ray or beside it.
    let frames = topo::test_support::edge_frames(&mid, &[0.0, 3e-9, 0.02, 0.37, 0.5, 1.0], band());
    for _ in 0..test_utils::fuzz::scaled(60) {
        let d = draw(&mut rng, kind, &frames);
        let (says, left) = d.boxed(0);
        let what = match side(&says) {
            Some(s) if left.is_empty() => format!("whole {s}"),
            Some(s) => format!("{s} beside an escalation"),
            None => "set aside".to_owned(),
        };
        *tally.entry(what).or_default() += 1;
        let Some(said) = side(&says).filter(|_| left.is_empty()) else {
            continue;
        };
        for (u, w) in [
            (0.0, 0.0),
            (1.0, 1.0),
            (0.0, 1.0),
            (1.0, 0.0),
            (0.5, 0.5),
            (0.23, 0.81),
        ] {
            let (m, _) = d.member(0, u, w);
            let at = format!(
                "{kind:?} length {:?} base {:?} slide {:?} by {:?} normal {:?}, the member \
                 at ({u}, {w}): the box reads {said}, it {m} ({replay})",
                d.param, d.base, d.slide, d.by, d.normal
            );
            match side(&m) {
                Some(s) if s == said => {}
                Some(_) => wrong.push(at),
                None => unread.push(at),
            }
        }
    }
    println!(
        "BOXED {kind:?}: {tally:?}, members that read nothing: {}",
        unread.len()
    );
    assert!(
        wrong.is_empty(),
        "{} wrong, the first {}",
        wrong.len(),
        wrong[0]
    );
    assert!(
        unread.is_empty(),
        "{} members of an answering box read nothing, the first {}",
        unread.len(),
        unread[0]
    );
}

#[test]
fn a_square_prism_is_read_as_its_members_are() {
    read_as_its_members_are(Kind::Square);
}

#[test]
fn an_ell_is_read_as_its_members_are() {
    read_as_its_members_are(Kind::Ell);
}

#[test]
fn a_skew_prism_is_read_as_its_members_are() {
    read_as_its_members_are(Kind::Skew);
}

#[test]
fn a_wedge_is_read_as_its_members_are() {
    read_as_its_members_are(Kind::Tip);
}

#[test]
fn a_plate_twelve_eps_thick_is_read_as_its_members_are() {
    read_as_its_members_are(Kind::Thin(12.0));
}

#[test]
fn a_plate_thirty_eps_thick_is_read_as_its_members_are() {
    read_as_its_members_are(Kind::Thin(30.0));
}

#[test]
fn a_disc_of_boxed_height_is_read_as_its_members_are() {
    read_as_its_members_are(Kind::DiscHeight);
}

#[test]
fn a_disc_of_boxed_radius_is_read_as_its_members_are() {
    read_as_its_members_are(Kind::DiscRadius);
}

/// The bodies of the comparison.
fn bodies(tol: Tol) -> Vec<(String, Body<f64>)> {
    let p = |x: f64, y: f64, b: f64| (Point2::new(x, y), b);
    let quarter = (TAU / 16.0).tan();
    let tube = || vec![p(2.5, 0.0, 1.0), p(1.5, 0.0, 1.0)];
    let frustum = || {
        vec![
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, 0.0),
            p(0.6, 1.0, 0.0),
            p(0.0, 1.0, 0.0),
        ]
    };
    let mut out: Vec<(String, Body<f64>)> = vec![
        ("disc2".into(), disc_of_arcs(2, 0.5, 1.0, tol)),
        ("disc3".into(), disc_of_arcs(3, 0.5, 1.0, tol)),
        ("boss".into(), boss_of_arcs(2, 1.0, 0.3, 0.5, 1.0, tol)),
        ("bored".into(), bored_block_of_arcs(2, 1.0, 1.0, 0.3, tol)),
        (
            "fillet".into(),
            prism(
                vec![
                    p(0.0, 0.0, 0.0),
                    p(1.0, 0.0, 0.0),
                    p(1.0, 0.8, quarter),
                    p(0.8, 1.0, 0.0),
                    p(0.0, 1.0, 0.0),
                ],
                1.0,
                tol,
            ),
        ),
        (
            "frustum".into(),
            revolved_about_y(frustum(), Revolution::Full, tol),
        ),
        (
            "part frustum".into(),
            revolved_about_y(frustum(), Revolution::Partial(1.1), tol),
        ),
        ("hemisphere".into(), hemisphere_on_flat_base(1.0, tol)),
        (
            "torus".into(),
            revolved_about_y(tube(), Revolution::Full, tol),
        ),
        (
            "half torus".into(),
            revolved_about_y(tube(), Revolution::Partial(PI), tol),
        ),
        ("ell".into(), poly(&ELL, 1.0, tol)),
        ("skew".into(), poly(&SKEW, 1.0, tol)),
        ("tip".into(), poly(&TIP, 1.0, tol)),
    ];
    for m in [10.5, 12.0, 21.0, 30.0] {
        let w = m * tol.eps();
        out.push((format!("disc {m}"), disc_of_arcs(2, 0.5, w, tol)));
        out.push((format!("plate {m}"), poly(&SQUARE, w, tol)));
    }
    let inverted: Vec<_> = out
        .iter()
        .filter_map(|(n, b)| Some((format!("inverted {n}"), b.clone().revert().ok()?)))
        .collect();
    out.extend(inverted);
    out
}

/// **What each ray and each point reads at `f64`, written out**, for a
/// comparison of two heads: run at each, with `BAND_READINGS` a file.
#[test]
#[ignore = "probe: a dump for a comparison with another head"]
fn dump_the_readings_at_f64() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let mut rng = Rng::from_seed(0x5eed);
    let mut out = String::new();
    let per: usize = std::env::var("BAND_PER")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(400);
    let near = |k: f64| [k.next_down(), k, k.next_up(), k * 0.999, k * 1.001];
    let mut ks = vec![0.0, 0.3, 3.0, 5.0, 9.0, 12.0, 30.0];
    ks.extend(near(1.0));
    ks.extend(near(tol.k()));
    let mut in_band = 0;
    for (name, body) in bodies(tol) {
        for r in topo::test_support::each_aim(&body, band()) {
            writeln!(out, "{name} aim {r}").unwrap();
        }
        for r in topo::test_support::aimed_rays(&body, band()) {
            writeln!(out, "{name} reader {r}").unwrap();
        }
        let frames = topo::test_support::edge_frames(&body, &[0.0, 0.01, 0.4, 0.5, 1.0], band());
        for i in 0..per {
            let f = &frames[rng.below(frames.len())];
            let mut k = ks[rng.below(ks.len())] * eps;
            if rng.below(2) == 0 {
                k = -k;
            }
            let dir = match rng.below(3) {
                0 => f.into,
                1 => f.normal,
                _ => v3(unit(&mut rng)),
            };
            let n = match rng.below(3) {
                0 => f.normal,
                _ => v3(unit(&mut rng)),
            };
            let frame = Bracket::open();
            let r = topo::test_support::ray_at(&body, f.face, f.point + dir * k, n, band());
            in_band += usize::from(!frame.finish().escalations.is_empty());
            writeln!(out, "{name} ray {i}: {r}").unwrap();
        }
        // Points whose schedule rays pass an edge at a stated distance.
        for i in 0..per / 2 {
            let f = &frames[rng.below(frames.len())];
            let d = [
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 1.0],
                [0.5, 0.25, 1.0],
                [1.0, 0.5, 0.25],
            ][rng.below(5)];
            let d: Vec3<f64> = v3::<f64>(d).normalize();
            let side = d.cross(v3(unit(&mut rng))).normalize();
            let k = ks[rng.below(ks.len())] * eps;
            let q = f.point - d * rng.range(0.05, 2.0) + side * k;
            let frame = Bracket::open();
            let r = topo::point_in_solid(&body, q, band(), tol);
            let left = frame.finish();
            let left: Vec<_> = left.escalations.iter().map(|e| e.source).collect();
            writeln!(out, "{name} point {i}: {r:?} LEFT {left:?}").unwrap();
        }
    }
    println!("rays that left an escalation: {in_band}");
    std::fs::write(
        std::env::var("BAND_READINGS").expect("BAND_READINGS names the file"),
        out,
    )
    .unwrap();
}
