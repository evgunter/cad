//! **A lens cut short near its node by a third face**: two cylinders of
//! one radius whose axes cross, `A` about `z` and `B` turned `theta` from
//! it about `x`, tangent at the node `N = (r, 0, 0)`; the part of `A`
//! outside `B` near `N`, cut at `z = h`. Its three faces are `A`'s wall
//! and `B`'s (the lens, sharing the two arcs out of `N`) and the cap, each
//! wall with one edge of its own on the cap, the two standing about
//! `h²/2r` apart at most.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{SCALAR, Scalar as T};
use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};
use crate::construction::{FaceSurface, MefSite, MevSite};
use crate::{Body, EulerOpError, FaceKey};
use geom::{Curve3, Surface};
use geom_brep::{
    CertCheck, CertifyError, EdgeCurveSpec, EdgeDescriptionSpec, EqualCylinderSection, FaceSense,
    SurfacePair,
};
use geom_core::test_support::{RawEnds as _, fixture};
use geom_core::{Band, Point3, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn v(x: f64, y: f64, z: f64) -> Vec3<T> {
    Vec3::new(fixture(x), fixture(y), fixture(z))
}

fn mid(x: T) -> f64 {
    0.5 * (x.lo() + x.hi())
}

/// The parameter between `lo` and `hi` at which `read` is zero.
fn root(read: impl Fn(f64) -> f64, (mut lo, mut hi): (f64, f64)) -> f64 {
    let up = read(hi) > 0.0;
    for _ in 0..200 {
        let m = 0.5 * (lo + hi);
        if (read(m) > 0.0) == up {
            hi = m;
        } else {
            lo = m;
        }
    }
    0.5 * (lo + hi)
}

fn arc(
    (pair, on_pair): (SurfacePair, bool),
    carrier: &Curve3<T>,
    t: (f64, f64),
) -> EdgeCurveSpec<T> {
    let (t0, t1) = (fixture(t.0), fixture(t.1));
    EdgeCurveSpec {
        description: if on_pair {
            EdgeDescriptionSpec::OnPair {
                pair,
                declared: None,
            }
        } else {
            EdgeDescriptionSpec::Intersection {
                pair,
                selector: geom_brep::CurveSelector::Witness(carrier.mid_point(t0, t1)),
            }
        },
        carrier: geom_brep::StatedCurve::new(carrier.clone()),
        param_start: t0,
        param_end: t1,
    }
}

/// `spec` run from its start to its end, or the other way round.
fn directed(pair: (SurfacePair, bool), c: &Curve3<T>, (from, to): (f64, f64)) -> EdgeCurveSpec<T> {
    if from < to {
        arc(pair, c, (from, to))
    } else {
        let back = c.reversed();
        arc(pair, &back, (-from, -to))
    }
}

/// The lens and its wall, `B`'s wall and cap.
#[derive(Debug)]
struct CutLens {
    body: Body<T>,
    walls: [FaceKey; 2],
}

/// The lens cut at `h`, its edges stated as loci of the pair where `on_pair`
/// and as sections of it else, or the edge door's refusal of one of them.
fn cut_lens(r: f64, theta: f64, h: f64, on_pair: bool) -> Result<CutLens, EulerOpError> {
    let tol = Tol::witness();
    let (s, c) = theta.sin_cos();
    let wall = |axis: Vec3<T>, u: Vec3<T>| Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), axis, u),
        radius: geom::Radius::fixture(fixture(r), tol),
    };
    let (sa, sb) = (
        wall(v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
        wall(v(0.0, s, c), v(1.0, 0.0, 0.0)),
    );
    let reach = geom_brep::Reach::fixture(Point3::origin(), fixture(r));
    let Ok(EqualCylinderSection::TwoEllipses { e1, e2, nodes, .. }) =
        geom_brep::cylinder_cylinder_section(&sa, &sb, &reach.ball(), band())
    else {
        panic!("the table constructs the two ellipses");
    };
    assert!(mid(nodes[0].x) > 0.0, "the first node is N");
    // Out of `N`, `e1` from `π/2` and `e2` from `−π/2`, up to the cap.
    let up = |e: &Curve3<T>, at: f64| {
        let z = |t: f64| mid(e.eval(fixture(t)).z) - h;
        let side = if z(at + 0.1) > z(at - 0.1) { 1.0 } else { -1.0 };
        root(
            z,
            if side > 0.0 {
                (at, at + 1.5)
            } else {
                (at - 1.5, at)
            },
        )
    };
    let q = core::f64::consts::FRAC_PI_2;
    let (t1, t2) = (up(&e1, q), up(&e2, -q));
    let (n, p1, p2) = (
        e1.eval(fixture(q)),
        e1.eval(fixture(t1)),
        e2.eval(fixture(t2)),
    );
    let cap = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(fixture(0.0), fixture(0.0), fixture(h)),
            v(0.0, 0.0, 1.0),
            v(1.0, 0.0, 0.0),
        ),
    };
    let mut body = Body::new();
    let seed = body.mvfs(n, FaceSense::ALONG).unwrap();
    let kb = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: sb.clone(),
                sense: FaceSense::ALONG,
            },
        )
        .unwrap();
    let ka = body.add_surface(sa);
    let pair = (SurfacePair::new(ka, kb), on_pair);
    let a = body.mev(
        MevSite::Lone {
            r#loop: seed.r#loop,
        },
        p1,
        directed(pair, &e1, (q, t1)),
        tol,
    )?;
    let rim = Curve3::circle(
        Point3::new(fixture(0.0), fixture(0.0), fixture(h)),
        v(0.0, 0.0, 1.0),
        geom_core::Size::fixture(fixture(r)),
        v(1.0, 0.0, 0.0),
    );
    let kc = body.add_surface(cap.clone());
    let turn = |p: Point3<T>| mid(p.y).atan2(mid(p.x));
    let b = body.mev(
        MevSite::Fan {
            he1: a.he_minus,
            he2: a.he_minus,
        },
        p2,
        directed(
            (SurfacePair::new(ka, kc), on_pair),
            &rim,
            (turn(p1), turn(p2)),
        ),
        tol,
    )?;
    body.mef(
        MefSite::Chords {
            he1: b.he_minus,
            he2: a.he_plus,
        },
        directed(pair, &e2, (t2, -q)),
        FaceSurface::Shared {
            key: kb,
            sense: FaceSense::ALONG,
        },
        tol,
    )?;
    let holds = |body: &Body<T>, from, to| {
        let all: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        all.into_iter()
            .find(|&f| body.find_half_edge(f, from, to).is_some())
            .unwrap()
    };
    let (vn, v1, v2) = (seed.vertex, a.vertex, b.vertex);
    let rest = holds(&body, vn, v2);
    let chord = match geom_brep::plane_cylinder_section(&cap, &sb, &reach, band()) {
        Ok(geom_brep::PlaneCylinderSection::TiltedEllipse(e)) => {
            let y = |t: f64, p: Point3<T>| mid(e.eval(fixture(t)).y) - mid(p.y);
            // About the point of the ellipse at `y = 0`, `x > 0`.
            let near = (0..400)
                .map(|k| f64::from(k) * core::f64::consts::TAU / 400.0)
                .max_by(|&a, &b| {
                    let x = |t: f64| mid(e.eval(fixture(t)).x);
                    x(a).total_cmp(&x(b))
                })
                .unwrap();
            let span = (near - 1.0, near + 1.0);
            let (at1, at2) = (root(|t| y(t, p1), span), root(|t| y(t, p2), span));
            directed((SurfacePair::new(kb, kc), on_pair), &e, (at1, at2))
        }
        _ => {
            let (line, len) = geom::Line::chord(p1, p2);
            directed(
                (SurfacePair::new(kb, kc), on_pair),
                &Curve3::Line(line),
                (0.0, mid(len)),
            )
        }
    };
    let he = |body: &Body<T>, from, to| body.find_half_edge(rest, from, to).unwrap();
    let (at1, at2) = (he(&body, v1, vn), he(&body, v2, v1));
    body.mef(
        MefSite::Chords { he1: at1, he2: at2 },
        chord,
        FaceSurface::Shared {
            key: kb,
            sense: FaceSense::ALONG,
        },
        tol,
    )?;
    let walls = [holds(&body, vn, v1), holds(&body, vn, v2)];
    let top = body
        .faces()
        .map(|(k, _)| k)
        .find(|f| !walls.contains(f))
        .unwrap();
    for (f, key, along) in [(walls[0], ka, true), (walls[1], kb, false), (top, kc, true)] {
        let sense = FaceSense::of_same_sense(along);
        if body.get_face(f).unwrap().surface == key {
            body.set_face_sense(f, sense).unwrap();
        } else {
            body.set_face_surface(f, FaceSurface::Shared { key, sense })
                .unwrap();
        }
    }
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    Ok(CutLens { body, walls })
}

/// The radii the rows cut the lens at, and its crossing angles, each with the
/// least of [`BANDS`] at which the two arcs out of the node, as sections of
/// the walls, are creases the edge door certifies: the walls part past the
/// band along the arcs themselves, which the walls' angle there says and the
/// parting over the cap does not.
const RADII: [f64; 2] = [1.0, 3.0];
const ANGLES: [(f64, f64); 4] = [
    (1.65, 0.5),
    (core::f64::consts::FRAC_PI_2, 0.9),
    (1.0, 0.95),
    (0.3, 30.0),
];

/// How many bands apart the two walls stand at most, over the cap: under one
/// and past one.
const BANDS: [[f64; 4]; 2] = [[0.2, 0.5, 0.9, 0.95], [1.5, 3.0, 30.0, 300.0]];

/// The cap's height at which the two walls stand `bands` bands apart at
/// most, over the cap: `h²/2r` at every crossing angle.
fn height(r: f64, bands: f64) -> f64 {
    (2.0 * r * bands * band().escalate()).sqrt()
}

/// The lens of sections cut at `bands`, or `None` where the edge door refuses
/// its first arc, as it has to below `certified`: undecided whether the walls
/// cross along it, at one of its samples.
fn sections(r: f64, theta: f64, bands: f64, certified: f64) -> Option<CutLens> {
    let what = format!("{SCALAR}, r {r}, θ {theta}, {bands} bands apart");
    match cut_lens(r, theta, height(r, bands), false) {
        Ok(lens) => {
            assert!(bands >= certified, "{what}: the arcs certify");
            Some(lens)
        }
        Err(refused) => {
            assert!(bands < certified, "{what}: {refused:?}");
            assert!(
                matches!(
                    refused,
                    EulerOpError::DescriptionUncertified {
                        error: CertifyError::Escalated {
                            check: CertCheck::Transversality,
                            ..
                        },
                        ..
                    }
                ),
                "{what}: {refused:?}"
            );
            None
        }
    }
}

/// **A lens whose two walls nowhere part past the band is refused before
/// the embedding question is asked**: cut where they part by a fifth of a
/// band to nearly one at most, at each of [`RADII`] and [`ANGLES`]. The arcs
/// the walls share are no sections the edge door certifies, or, where they
/// are creases, the cap's two edges leave each of its corners along one ray
/// to within the band, and tier 3 cannot say how: `TiedVertexUnread` at both.
/// That is the one check that reads the lens too thin, since each arc is a
/// crease whose folded faces open from the node. Stated as loci of the pair
/// instead, the arcs are refused as no intrinsic edges, or as dihedrals in
/// the band. The pencil at the node holds no parting to a length, so this is
/// what keeps such a lens from being read `Embedded`. Red if one passes
/// tier 3.
#[test]
fn a_lens_cut_short_in_the_band_is_refused_before_it_is_embedded() {
    use crate::ValidationError as V;
    for r in RADII {
        for (theta, certified) in ANGLES {
            for bands in BANDS[0] {
                let what = format!("{SCALAR}, r {r}, θ {theta}, {bands} bands apart");
                let refused = |lens: &CutLens| {
                    let tier_3 = crate::geometric(&lens.body, Tol::witness());
                    tier_3.map(|_| ()).expect_err(&what)
                };
                if let Some(lens) = sections(r, theta, bands, certified) {
                    let found = refused(&lens);
                    let tied = |e: &&V| matches!(e, V::TiedVertexUnread { .. });
                    assert_eq!(found.iter().filter(tied).count(), 2, "{what}: {found:?}");
                    let of_an_edge =
                        |e: &V| matches!(e, V::SliverDihedral { .. } | V::MixedDihedral { .. });
                    assert!(!found.iter().any(of_an_edge), "{what}: {found:?}");
                }
                let found = refused(&cut_lens(r, theta, height(r, bands), true).expect(&what));
                let at_an_arc = |e: &V| {
                    matches!(
                        e,
                        V::SliverDihedral { .. } | V::TransverseNotIntrinsic { .. }
                    )
                };
                assert!(found.iter().any(at_an_arc), "{what}: {found:?}");
            }
        }
    }
}

/// **A lens cut short past the band is embedded**: the walls, and the whole
/// body, cut where the walls part by one and a half to three hundred bands at
/// most, at each of [`RADII`] and [`ANGLES`] whose arcs the edge door
/// certifies there ([`sections`]). Red if the pencil holds the parting
/// at the node to a length the cut takes away.
#[test]
fn a_lens_cut_short_past_the_band_is_embedded() {
    for r in RADII {
        for (theta, certified) in ANGLES {
            for bands in BANDS[1] {
                let Some(lens) = sections(r, theta, bands, certified) else {
                    continue;
                };
                let of = crate::geometric(&lens.body, Tol::witness()).expect("tier 3 passes");
                let all = lens.body.faces().map(|(k, _)| k).collect();
                for faces in [lens.walls.to_vec(), all] {
                    let budgets = Budgets {
                        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                        max_cell_pairs: 65_536,
                    };
                    let got = crate::clearance::embedded(&of, faces, band(), budgets).verdict;
                    assert!(
                        matches!(got, Embedding::Embedded),
                        "{SCALAR}, r {r}, θ {theta}, {bands} bands apart: {got:?}"
                    );
                }
            }
        }
    }
}
