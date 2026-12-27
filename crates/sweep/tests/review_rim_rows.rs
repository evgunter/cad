//! Review rows for PR 11325: `topo`'s `rim_closes` on rims made by hand, each
//! member a polygon's face. The pinwheels go red without `runs_along_whole`, and
//! the three and four on one square where an edge that runs its own way is let by.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom::Curve3;
use geom_brep::{EdgeCurveSpec, FaceSense, StatedCurve};
use geom_core::{Band, Point3, Real, Size, Tol, Vec3};
use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
use topo::{Body, FaceKey};

#[derive(Clone, Debug)]
enum Way {
    Line,
    /// About a centre, an axis and by an angle from the edge's start.
    Arc([f64; 3], [f64; 3], f64),
}
type Poly = Vec<([f64; 3], Way)>;

fn p3(p: [f64; 3]) -> Point3<f64> {
    Point3::new(p[0], p[1], p[2])
}
fn v3(p: [f64; 3]) -> Vec3<f64> {
    Vec3::new(p[0], p[1], p[2])
}

fn spec(from: [f64; 3], to: [f64; 3], way: &Way) -> EdgeCurveSpec<f64> {
    match way {
        Way::Line => EdgeCurveSpec::line_between(p3(from), p3(to)),
        Way::Arc(c, a, by) => {
            let r = p3(from) - p3(*c);
            let circle = Curve3::circle(p3(*c), v3(*a) * by.signum(), Size::fixture(r.norm()), r);
            EdgeCurveSpec::arc_of_circle(StatedCurve::new(circle), 0.0, by.abs()).unwrap()
        }
    }
}

/// Each polygon a pillow of its own, and the face that runs it as listed.
fn faces(polys: &[Poly], tol: Tol) -> (Body<f64>, Vec<FaceKey>) {
    let mut b = Body::<f64>::new();
    let mut members = Vec::new();
    for poly in polys {
        let seed = b.mvfs(p3(poly[0].0), FaceSense::ALONG).unwrap();
        let n = poly.len();
        let mut tip = None;
        let mut first = None;
        for i in 0..n - 1 {
            let (from, way) = &poly[i];
            let to = poly[i + 1].0;
            let site = match tip {
                None => MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                Some(he) => MevSite::Fan { he1: he, he2: he },
            };
            let e = b.mev(site, p3(to), spec(*from, to, way), tol).unwrap();
            first.get_or_insert(e.he_plus);
            tip = Some(e.he_minus);
        }
        let (from, way) = &poly[n - 1];
        let close = spec(*from, poly[0].0, way);
        let e = if let Some(tip) = tip {
            b.mef(
                MefSite::Chords {
                    he1: tip,
                    he2: first.unwrap(),
                },
                close,
                FaceSurface::Inherit,
                tol,
            )
            .unwrap()
        } else {
            b.mef(
                MefSite::Lone {
                    r#loop: seed.r#loop,
                },
                close,
                FaceSurface::Inherit,
                tol,
            )
            .unwrap()
        };
        members.push(b.face_of_half_edge(first.unwrap_or(e.he_plus)).unwrap());
    }
    (b, members)
}

fn ask(polys: &[Poly]) -> bool {
    let tol = Tol::witness();
    let (b, m) = faces(polys, tol);
    topo::test_support::rim_closes(&b, &m, Band::linear(tol).unwrap())
}

fn lines(p: &[[f64; 2]]) -> Poly {
    p.iter().map(|q| ([q[0], q[1], 0.0], Way::Line)).collect()
}
fn back(p: &[[f64; 2]]) -> Poly {
    let mut p = p.to_vec();
    p.reverse();
    lines(&p)
}
/// A circle of radius `r` about `(x, 0)` from the azimuths `at`, each way.
fn ring(x: f64, r: f64, at: &[f64], dir: f64) -> Poly {
    let n = at.len();
    let on = |a: f64| [x + r * a.cos(), r * a.sin(), 0.0];
    (0..n)
        .map(|i| {
            let i = if dir > 0.0 { i } else { n - 1 - i };
            let next = if dir > 0.0 {
                (i + 1) % n
            } else {
                (i + n - 1) % n
            };
            let mut by = at[next] - at[i];
            if dir > 0.0 && by <= 0.0 {
                by += std::f64::consts::TAU
            }
            if dir < 0.0 && by >= 0.0 {
                by -= std::f64::consts::TAU
            }
            (on(at[i]), Way::Arc([x, 0.0, 0.0], [0.0, 0.0, 1.0], by))
        })
        .collect()
}

/// Four rectangles about a square hole `h` wide, each running past one corner
/// of it, and the rest of the plane outside them: every edge has another that
/// runs back along part of it.
fn pinwheel(h: f64) -> Vec<Poly> {
    vec![
        lines(&[[0.0, -1.0], [1.0 + h, -1.0], [1.0 + h, 0.0], [0.0, 0.0]]),
        lines(&[[h, 0.0], [1.0 + h, 0.0], [1.0 + h, 1.0 + h], [h, 1.0 + h]]),
        lines(&[[-1.0, h], [h, h], [h, 1.0 + h], [-1.0, 1.0 + h]]),
        lines(&[[-1.0, -1.0], [0.0, -1.0], [0.0, h], [-1.0, h]]),
        back(&[
            [-1.0, -1.0],
            [1.0 + h, -1.0],
            [1.0 + h, 1.0 + h],
            [-1.0, 1.0 + h],
        ]),
    ]
}

/// **A rim closes only where all of it runs back along itself, once.**
#[test]
fn a_rim_closes_only_where_all_of_it_runs_back() {
    let e = Tol::witness().eps();
    let sq = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let fine = [
        [0.0, 0.0],
        [0.4, 0.0],
        [1.0, 0.0],
        [1.0, 1.0],
        [0.3, 1.0],
        [0.0, 1.0],
    ];
    let dot = [[3.0, 0.0], [3.1, 0.0], [3.0, 0.1]];
    let shifted = |d: f64| sq.map(|[x, y]| [x + d, y]);
    let notched = |w: f64, d: f64| {
        vec![
            [0.0, 0.0],
            [0.5, 0.0],
            [0.5, d],
            [0.5 + w, d],
            [0.5 + w, 0.0],
            [1.0, 0.0],
            [1.0, 1.0],
            [0.0, 1.0],
        ]
    };
    let spiked = |w: f64, d: f64| {
        vec![
            [0.0, 0.0],
            [0.5, 0.0],
            [0.5 + 0.5 * w, d],
            [0.5 + w, 0.0],
            [1.0, 0.0],
            [1.0, 1.0],
            [0.0, 1.0],
        ]
    };
    let table: Vec<(&str, bool, Vec<Poly>)> = vec![
        (
            "a square and itself back",
            true,
            vec![lines(&sq), back(&sq)],
        ),
        ("split elsewhere", true, vec![lines(&sq), back(&fine)]),
        (
            "both split elsewhere",
            true,
            vec![
                lines(&[[0.0, 0.0], [0.7, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
                back(&fine),
            ],
        ),
        ("the same way twice", false, vec![lines(&sq), lines(&sq)]),
        ("one alone", false, vec![lines(&sq)]),
        (
            "beside a triangle",
            false,
            vec![lines(&sq), back(&sq), lines(&dot)],
        ),
        (
            "three on one square",
            false,
            vec![lines(&sq), back(&sq), lines(&sq)],
        ),
        (
            "four on one square",
            false,
            vec![lines(&sq), back(&sq), lines(&sq), back(&sq)],
        ),
        (
            "half of it covered twice",
            false,
            vec![
                lines(&sq),
                back(&sq),
                back(&[[0.0, 0.0], [1.0, 0.0], [1.0, 0.5], [0.0, 0.5]]),
            ],
        ),
        (
            "a half back",
            false,
            vec![
                lines(&sq),
                back(&[[0.0, 0.0], [1.0, 0.0], [1.0, 0.5], [0.0, 0.5]]),
            ],
        ),
        (
            "two halves back",
            true,
            vec![
                lines(&sq),
                back(&[[0.0, 0.0], [1.0, 0.0], [1.0, 0.5], [0.0, 0.5]]),
                back(&[[0.0, 0.5], [1.0, 0.5], [1.0, 1.0], [0.0, 1.0]]),
            ],
        ),
        ("a pinwheel about a hole", false, pinwheel(1.0)),
        ("a pinwheel about a hole of 1e-3", false, pinwheel(1e-3)),
        (
            "a pinwheel about a hole of 100 eps",
            false,
            pinwheel(100.0 * e),
        ),
        (
            "a pinwheel about a hole of 20 eps",
            false,
            pinwheel(20.0 * e),
        ),
        ("a pinwheel about a hole of 5 eps", false, pinwheel(5.0 * e)),
        (
            "two pairs 5 eps apart",
            false,
            vec![
                lines(&sq),
                back(&sq),
                lines(&shifted(5.0 * e)),
                back(&shifted(5.0 * e)),
            ],
        ),
        (
            "shifted by eps/10",
            true,
            vec![lines(&sq), back(&shifted(0.1 * e))],
        ),
        (
            "shifted by 3 eps",
            false,
            vec![lines(&sq), back(&shifted(3.0 * e))],
        ),
        (
            "shifted by 9 eps",
            false,
            vec![lines(&sq), back(&shifted(9.0 * e))],
        ),
        (
            "shifted by 30 eps",
            false,
            vec![lines(&sq), back(&shifted(30.0 * e))],
        ),
        (
            "a notch 20 eps wide, deep",
            false,
            vec![lines(&sq), back(&notched(20.0 * e, 0.3))],
        ),
        (
            "a notch 100 eps wide, deep",
            false,
            vec![lines(&sq), back(&notched(100.0 * e, 0.3))],
        ),
        (
            "a notch 20 eps wide, 20 deep",
            false,
            vec![lines(&sq), back(&notched(20.0 * e, 20.0 * e))],
        ),
        (
            "a spike 20 eps wide, deep",
            false,
            vec![lines(&sq), back(&spiked(20.0 * e, 0.3))],
        ),
        (
            "a spike 1e-3 wide, 20 eps deep",
            false,
            vec![lines(&sq), back(&spiked(1e-3, 20.0 * e))],
        ),
        (
            "a circle and itself back",
            true,
            vec![
                ring(0.0, 1.0, &[0.0, 2.0], 1.0),
                ring(0.0, 1.0, &[0.0, 2.0], -1.0),
            ],
        ),
        (
            "arcs split elsewhere",
            true,
            vec![
                ring(0.0, 1.0, &[0.0, 2.0, 4.0], 1.0),
                ring(0.0, 1.0, &[1.0, 3.0, 5.0], -1.0),
            ],
        ),
        (
            "arcs, a long one",
            true,
            vec![
                ring(0.0, 1.0, &[0.0, 0.5], 1.0),
                ring(0.0, 1.0, &[1.0, 1.2], -1.0),
            ],
        ),
        (
            "two circles that touch",
            false,
            vec![
                ring(0.0, 1.0, &[0.0, 2.0], 1.0),
                ring(2.0, 1.0, &[0.0, 2.0], -1.0),
            ],
        ),
        (
            "two circles that touch within",
            false,
            vec![
                ring(0.0, 1.0, &[0.0, 2.0], 1.0),
                ring(0.5, 0.5, &[0.0, 2.0], -1.0),
            ],
        ),
        (
            "within, the inner near as large",
            false,
            vec![
                ring(0.0, 1.0, &[0.0, 2.0], 1.0),
                ring(1e-4, 1.0 - 1e-4, &[0.0, 2.0], -1.0),
            ],
        ),
        (
            "two touching circles and a third's",
            false,
            vec![
                ring(0.0, 1.0, &[0.0, 2.0], 1.0),
                ring(0.0, 1.0, &[0.0, 2.0], -1.0),
                ring(1.5, 0.5, &[0.0, 2.0], 1.0),
            ],
        ),
        (
            "a radius less by eps/3",
            true,
            vec![
                ring(0.0, 1.0, &[0.0, 2.0], 1.0),
                ring(0.0, 1.0 - 0.3 * e, &[0.0, 2.0], -1.0),
            ],
        ),
        (
            "a radius less by 3 eps",
            false,
            vec![
                ring(0.0, 1.0, &[0.0, 2.0], 1.0),
                ring(0.0, 1.0 - 3.0 * e, &[0.0, 2.0], -1.0),
            ],
        ),
        (
            "an ellipse's worth of chord",
            false,
            vec![
                ring(0.0, 1.0, &[0.0, 2.0], 1.0),
                back(&[[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]]),
            ],
        ),
    ];
    for (what, want, polys) in &table {
        assert_eq!(ask(polys), *want, "{what}");
    }
}
