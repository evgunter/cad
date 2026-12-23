//! Review probe: two bands about two axes whose coordinates move on their
//! own over one bracket. Their sheet frames have equal ends and equal own
//! numbers, and are two frames.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::sym::with_session_rules;
use geom_core::{
    Arc2, Band, Decide, Interval, ParamSymbol, Point2, Sym, SymBudget, SymRules, Tol,
};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::blend::{BlendRequest, Meet, fillet_edges};
use sweep::test_support::band_reach;
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{EdgeKey, FinishedBody as _, LeafBody as _};

type Boxed = Sym<Interval>;

fn hole() -> f64 {
    std::env::var("PROBE_HOLE").map_or(0.78, |h| h.parse().unwrap())
}
const C: f64 = 0.1;

fn washer<T: Decide + topo::AtRestPolicy>(a: T, b: T) -> topo::Body<T> {
    let f = T::from_f64;
    let ring = |cx: T, r: f64, turn: f64| {
        RawLoop::new([(
            Point2::new(cx + f(r), f(0.0)),
            Segment::Arc(Arc2 {
                centre: Point2::new(cx, f(0.0)),
                radius: f(r),
                sweep: f(turn * std::f64::consts::TAU),
            }),
        )])
    };
    let tol = Tol::witness();
    let p = Profile::new(
        SketchPlane::xy(),
        vec![ring(a, 1.0, 1.0), ring(b, hole(), -1.0)],
    )
    .validate(tol)
    .unwrap_or_else(|e| panic!("profile {e:?}"));
    extrude(
        &p,
        Extrusion::Distance {
            depth: f(1.0),
            side: ExtrudeSide::Along,
        },
        tol,
    )
    .unwrap_or_else(|e| panic!("extrude {e:?}"))
    .body
    .into_body()
}

fn top_rims<T: Decide>(body: &topo::Body<T>, z: impl Fn(T) -> bool) -> Vec<EdgeKey> {
    let top = |v| z(topo::readback::vertex_point(body, v).unwrap().z);
    let out: Vec<_> = body
        .edges()
        .map(|(k, _)| k)
        .filter(|&k| {
            let (s, e) = body.edge_vertices(k).unwrap();
            top(s) && top(e)
        })
        .collect();
    assert_eq!(out.len(), 2, "two top rims");
    out
}

fn asked<T: Decide + topo::AtRestPolicy + geom_core::Bounds>(
    what: &str,
    a: T,
    b: T,
    z: impl Fn(T) -> bool,
) -> (bool, bool)
where
    T::Finished: topo::FinishedBody<Scalar = T>,
{
    let tol = Tol::witness();
    let body = washer(a, b);
    let rims = top_rims(&body, z);
    let req = BlendRequest {
        body: &body,
        records: &topo::ContactRecords::default(),
        meets: Meet::edges(rims.clone()),
        size: geom_core::Size::fixture(T::from_f64(C)),
    };
    let r = band_reach(&req, Band::linear(tol).unwrap());
    println!("{what}: band_reach {}", short(&r.as_ref().err()));
    if std::env::var("PROBE_METER_ONLY").is_ok() {
        return (r.is_ok(), false);
    }
    let whole = sweep::test_support::at_rest(&body, tol);
    let f = fillet_edges(&whole, &rims, T::from_f64(C), tol);
    println!("{what}: fillet {}", short(&f.as_ref().err().map(|e| &e.error)));
    (r.is_ok(), f.is_ok())
}

fn short(e: &Option<impl std::fmt::Debug>) -> String {
    match e {
        None => "OK".into(),
        Some(e) => format!("REFUSED {:.400}", format!("{e:?}")),
    }
}

#[test]
fn two_axes_over_one_bracket() {
    let arg = |n: &str| std::env::var(n).ok();
    let widths = arg("PROBE_W").map_or(vec![0.005], |w| vec![w.parse().unwrap()]);
    let ties = arg("PROBE_TIED").map_or(vec![false, true], |t| vec![t == "1"]);
    for w in widths {
        for (sa, sb) in [(0.0, 0.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            asked(&format!("f64 w={w} a={} b={}", sa * w, sb * w), sa * w, sb * w, |z| z > 0.5);
        }
        for tied in ties.clone() {
            let budget = SymBudget { max_terms: 4096, max_degree: 128 };
            with_session_rules(budget, SymRules::shipped(), || {
                let p = |n| {
                    Boxed::param_over(ParamSymbol::new(n), Interval::from_bounds(-w, w), -w, w)
                };
                let a = p(1);
                let b = if tied { a } else { p(2) };
                asked(&format!("box w={w} tied={tied}"), a, b, |z| {
                    use geom_core::Bounds as _;
                    z.ends().is_some_and(|e| e.lo() > 0.5)
                });
            });
        }
    }
}
