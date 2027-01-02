//! **A ring-lane island on a spline wall winds by paths along the
//! wall's iso curves** ([`super::path_island_winding_closed_by`]), and
//! re-homes its bystanders the same way ([`super::path_ring_side`]): a
//! flat spline sheet holding an island of four straight spline edges,
//! each the certified section of the wall by a plane, its last side the
//! closing chord; and the same sheet halved by a chord from one of its
//! own sides to the opposite one.

test_utils::gated_to![
    "crates/topo/src/chord_join.rs",
    "crates/topo/src/ring_path.rs",
    "crates/topo/src/ring_path/spline_wall.rs",
    "crates/geom-brep/src/curve_pair.rs",
    "crates/geom-brep/src/curve_pair/",
];

use super::sibling_escalation_rows::{band, tol};
use super::*;
use crate::euler::{FaceSurface, MefSite, MevSite};
use geom_core::spline::KnotVector;

/// The island's corners on the flat sheet, counterclockwise about `+z`.
const CORNERS: [(f64, f64); 4] = [(0.3, 0.3), (0.7, 0.3), (0.7, 0.7), (0.3, 0.7)];

fn on((u, v): (f64, f64)) -> Point3<f64> {
    Point3::new(u, v, 0.0)
}

/// How the sheet's chart and face are laid on the plane `z = 0`: the
/// chart `(x, y)`, whose normal is `+z`, or `(y, x)`, whose normal is
/// `−z`; and the face's sense, its outward normal the chart's or its
/// opposite.
#[derive(Clone, Copy)]
struct Cfg {
    transposed: bool,
    sense: geom_brep::FaceSense,
}

impl Cfg {
    /// The chart point of the sheet's point `(x, y, 0)`.
    fn chart(self, (x, y): (f64, f64)) -> geom_core::Point2<f64> {
        if self.transposed {
            geom_core::Point2::new(y, x)
        } else {
            geom_core::Point2::new(x, y)
        }
    }
}

/// The flat spline sheet over the square `[0.05, 0.95]²` of `z = 0`,
/// one bilinear span, each side a straight edge stated by the iso line
/// it lies on. The body and the sheet's face.
fn sheet(cfg: Cfg) -> (Body<f64>, FaceKey) {
    let kv = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let chart = geom::NurbsSurface::new(
        kv(),
        kv(),
        if cfg.transposed {
            vec![
                on((0.0, 0.0)),
                on((1.0, 0.0)),
                on((0.0, 1.0)),
                on((1.0, 1.0)),
            ]
        } else {
            vec![
                on((0.0, 0.0)),
                on((0.0, 1.0)),
                on((1.0, 0.0)),
                on((1.0, 1.0)),
            ]
        },
        vec![1.0; 4],
    )
    .unwrap();
    let uv = [(0.05, 0.05), (0.95, 0.05), (0.95, 0.95), (0.05, 0.95)];
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(on(uv[0]), geom_brep::FaceSense::ALONG).unwrap();
    let key = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: geom::Surface::Nurbs(std::sync::Arc::new(chart)),
                sense: cfg.sense,
            },
        )
        .unwrap();
    let edge = |a: (f64, f64), b: (f64, f64)| {
        let line = EdgeCurveSpec::line_between(on(a), on(b));
        let len = line.param_end;
        EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::chart_image(key, {
                let (p0, pl) = (cfg.chart(a), (cfg.chart(b) - cfg.chart(a)) / len);
                geom_brep::Pcurve::iso_line_for_tests([p0.x, p0.y], [pl.x, pl.y])
                    .expect("the ring's edges run along the chart's axes")
            }),
            ..line
        }
    };
    let first = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            on(uv[1]),
            edge(uv[0], uv[1]),
            tol(),
        )
        .unwrap();
    let mut tip = first;
    for k in 2..4 {
        tip = body
            .mev(
                MevSite::Fan {
                    he1: tip.he_minus,
                    he2: tip.he_minus,
                },
                on(uv[k]),
                edge(uv[k - 1], uv[k]),
                tol(),
            )
            .unwrap();
    }
    let after = body.get_half_edge(tip.he_plus).unwrap().next;
    let face = body
        .mef(
            MefSite::Chords {
                he1: first.he_plus,
                he2: after,
            },
            edge(uv[0], uv[3]),
            FaceSurface::Shared {
                key,
                sense: cfg.sense,
            },
            tol(),
        )
        .unwrap()
        .face;
    (body, face)
}

/// The plane through `a` and `b` square to the sheet, a surface the
/// body gains.
fn plane_through(
    body: &mut Body<f64>,
    (a, b): (Point3<f64>, Point3<f64>),
) -> crate::geometry::SurfaceKey {
    let along = (b - a).normalize();
    body.add_surface(geom::Surface::Plane {
        frame: geom::Frame::new(a, Vec3::unit_z().cross(along), along),
    })
}

/// The certified spec of the straight spline from `a` to `b` on the
/// sheet, described as the section of the wall `wall` by `plane`.
fn side(
    (wall, plane): (crate::geometry::SurfaceKey, crate::geometry::SurfaceKey),
    (a, b): (Point3<f64>, Point3<f64>),
) -> EdgeCurveSpec<f64> {
    let net = geom::NurbsCurve3::new(
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        vec![a, b],
        vec![1.0, 1.0],
    )
    .unwrap();
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
    EdgeCurveSpec {
        description: geom_brep::EdgeDescriptionSpec::Intersection {
            pair: geom_brep::SurfacePair::new(wall, plane),
            selector: geom_brep::CurveSelector::Witness(carrier.mid_point(0.0, 1.0)),
        },
        carrier: geom_brep::StatedCurve::new(carrier),
        param_start: 0.0,
        param_end: 1.0,
    }
}

/// An empty ring of `face` at the chart point `p`: a strut from the
/// outer loop's first vertex, straight on the flat chart and stated by
/// its image there, then killed.
fn ring_at(
    cfg: Cfg,
    body: &mut Body<f64>,
    face: FaceKey,
    wall: crate::geometry::SurfaceKey,
    p: (f64, f64),
) -> LoopKey {
    let outer = body.get_face(face).unwrap().outer;
    let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("outer is a cycle");
    };
    let from = body.half_edge_start_point(first).unwrap();
    let line = EdgeCurveSpec::line_between(from, on(p));
    let len = line.param_end;
    let image = geom::NurbsCurve2::new(
        KnotVector::clamped(vec![0.0, 0.0, len, len], 1).unwrap(),
        vec![cfg.chart((from.x, from.y)), cfg.chart(p)],
        vec![1.0; 2],
    )
    .unwrap();
    let strut = body
        .mev(
            MevSite::Fan {
                he1: first,
                he2: first,
            },
            on(p),
            EdgeCurveSpec {
                description: geom_brep::EdgeDescriptionSpec::chart_image(
                    wall,
                    geom_brep::Pcurve::General(std::sync::Arc::new(image)),
                ),
                ..line
            },
            tol(),
        )
        .unwrap();
    body.kemr(strut.he_plus, strut.he_minus).unwrap().ring
}

/// The flat sheet with a ring through `corners` in order, its last side
/// left to the closing chord, and a bystander ring at each of `points`:
/// the island's winding as the ring lane reads it, then, after the
/// chord's `mef`, whether each bystander moved to the island.
fn island(
    cfg: Cfg,
    corners: [(f64, f64); 4],
    points: &[(f64, f64)],
) -> (Result<Sign, crate::chord_join::WindingMargin>, Vec<bool>) {
    let (mut body, face) = sheet(cfg);
    let wall = body.get_face(face).unwrap().surface;
    // A null edge holds the sheet open, as a boolean's wall is held
    // while its chords are joined: a complete spline face takes no new
    // half-edge.
    let outer = body.get_face(face).unwrap().outer;
    let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("outer is a cycle");
    };
    body.mev_null(
        MevSite::Fan {
            he1: first,
            he2: first,
        },
        crate::null::NewVertexSide::Above,
    )
    .unwrap();
    let rings: Vec<LoopKey> = points
        .iter()
        .map(|&p| ring_at(cfg, &mut body, face, wall, p))
        .collect();
    let ring = ring_at(cfg, &mut body, face, wall, corners[0]);
    let mut tip: Option<crate::construction::MevCreated> = None;
    let mut first = None;
    for k in 0..3 {
        let site = match &tip {
            None => MevSite::Lone { r#loop: ring },
            Some(h) => MevSite::Fan {
                he1: h.he_minus,
                he2: h.he_minus,
            },
        };
        let ends = (on(corners[k]), on(corners[k + 1]));
        let plane = plane_through(&mut body, ends);
        let spec = side((wall, plane), ends);
        let made = body.mev(site, on(corners[k + 1]), spec, tol()).unwrap();
        first.get_or_insert(made.he_plus);
        tip = Some(made);
    }
    let (first, last) = (first.unwrap(), tip.unwrap().he_plus);
    // The chord's plane, the chord as it closes the run, back to its
    // start, and as `mef` mints it, from the run's first vertex to its
    // last.
    let ends = (on(corners[3]), on(corners[0]));
    let plane = plane_through(&mut body, ends);
    let closing = side((wall, plane), ends);
    let chord = side((wall, plane), (ends.1, ends.0));
    let arc = CertifiedArc::unproven(&closing.carrier, (0.0, 1.0)).unwrap();
    let wound = path_island_winding_closed_by(
        &body,
        face,
        (first, last),
        (Some(&closing), Some(&arc)),
        band(),
    )
    .unwrap();
    let after = body.get_half_edge(last).unwrap().next;
    let made = body
        .mef(
            MefSite::Chords {
                he1: first,
                he2: after,
            },
            chord,
            FaceSurface::Shared {
                key: wall,
                sense: cfg.sense,
            },
            tol(),
        )
        .unwrap();
    let remainder = body.get_half_edge(after).unwrap().parent_loop;
    ChordJoiner::new(band())
        .rehome_rings(
            &mut body,
            (face, remainder),
            made.face,
            &super::StillToJoin::none(),
            tol(),
        )
        .unwrap();
    let moved = rings
        .into_iter()
        .map(|r| body.get_loop(r).unwrap().face == made.face)
        .collect();
    (wound, moved)
}

/// **An island on a spline wall winds as its corners turn about the
/// wall's outward normal**, whichever way the chart is laid and
/// whichever sense the face takes: corners counterclockwise about `+z`
/// wind positive where the outward normal is `+z` (the chart `(x, y)`
/// at sense `true`, the chart `(y, x)` at sense `false`) and negative
/// where it is `−z`, and the same corners taken the other way round
/// wind the opposite.
#[test]
fn a_spline_wall_island_winds_as_its_corners_turn_about_the_outward_normal() {
    let [a, b, c, d] = CORNERS;
    for (transposed, sense, want) in [
        (false, true, Sign::Positive),
        (true, true, Sign::Negative),
        (false, false, Sign::Negative),
        (true, false, Sign::Positive),
    ] {
        let cfg = Cfg {
            transposed,
            sense: geom_brep::FaceSense::of_same_sense(sense),
        };
        let (wound, _) = island(cfg, CORNERS, &[]);
        assert_eq!(
            wound,
            Ok(want),
            "transposed {transposed}, sense {sense}: counterclockwise about +z"
        );
        let (wound, _) = island(cfg, [a, d, c, b], &[]);
        assert_eq!(
            wound,
            Ok(want.flip()),
            "transposed {transposed}, sense {sense}: clockwise about +z"
        );
    }
}

/// **An island's bystanders are placed by the square they stand in or
/// out of**, on the chart as laid and on the transposed chart of a
/// reversed face: after the chord's `mef`, the bystanders inside the
/// island's square move to its face, one a thousand ε inside its chord
/// included, and those outside stay, one a thousand ε outside it
/// included.
#[test]
fn a_spline_wall_island_places_its_bystanders() {
    // The chord is the side `x = 0.3`.
    let hair = 1e3 * tol().eps();
    let points = [
        (0.5, 0.5),
        (0.35, 0.65),
        (0.3 + hair, 0.5),
        (0.3 - hair, 0.5),
        (0.1, 0.5),
        (0.85, 0.2),
    ];
    let want = [true, true, true, false, false, false];
    for (transposed, sense) in [(false, true), (true, false)] {
        let (_, moved) = island(
            Cfg {
                transposed,
                sense: geom_brep::FaceSense::of_same_sense(sense),
            },
            CORNERS,
            &points,
        );
        assert_eq!(moved, want, "transposed {transposed}, sense {sense}");
    }
}

/// What says that the sheet's own sides lie on it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Held {
    /// Their description in the wall's chart, and their rows.
    Both,
    /// Their description alone.
    Description,
    /// Their rows alone, each on the sheet's side of its edge: the edge is described
    /// on the plane across it, as a cap's rim is.
    Row,
}

/// Gives the face across `face`'s sides a plane, which they lie in, and describes
/// them on it.
fn lay_the_back_on_a_plane(body: &mut Body<f64>, face: FaceKey) {
    let back = body.faces().map(|(f, _)| f).find(|&f| f != face).unwrap();
    let plane = body
        .set_face_surface_unvouched_for_tests(
            back,
            FaceSurface::New {
                surface: geom::Surface::Plane {
                    frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                },
                // The sheet's face looks up, and the one behind it down.
                sense: geom_brep::FaceSense::of_same_sense(false),
            },
        )
        .unwrap();
    let outer = body.get_face(face).unwrap().outer;
    for edge in loop_edges(body, outer).unwrap() {
        let (a, b) = {
            let curve = body.edge(edge).unwrap().certified().unwrap();
            let (t0, t1) = curve.params();
            (curve.carrier().eval(t0), curve.carrier().eval(t1))
        };
        let line = EdgeCurveSpec::line_between(a, b);
        let along = (b - a) / line.param_end;
        let image = geom_brep::Pcurve::iso_line_for_tests([a.x, a.y], [along.x, along.y]);
        let described = EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::chart_image(plane, image.unwrap()),
            ..line
        };
        body.set_edge_curve(edge, described, tol()).unwrap();
    }
}

/// The sheet halved by a chord across `x = 0.5`, from its bottom side to its
/// top one, with a bystander ring at each of `points`: whether each
/// moved to the piece that holds `x > 0.5`, the sheet's own sides recorded as
/// `held` says.
fn halved(cfg: Cfg, points: &[(f64, f64)], held: Held) -> Result<Vec<bool>, JoinError> {
    let (mut body, face) = sheet(cfg);
    if held == Held::Row {
        lay_the_back_on_a_plane(&mut body, face);
    }
    // An operand's face holds its rows, which the finish writes.
    crate::mint_pcurves(&mut body, tol()).unwrap();
    let wall = body.get_face(face).unwrap().surface;
    let outer = body.get_face(face).unwrap().outer;
    // The two sides the chord ends on, each parted at `x = 0.5`.
    for level in [0.05, 0.95] {
        let across = |body: &Body<f64>, e: &EdgeKey| {
            let mid = body.edge(*e).unwrap().certified().unwrap().mid_point();
            (mid.x - 0.5).abs() < 1e-9 && (mid.y - level).abs() < 1e-9
        };
        let edge = loop_edges(&body, outer)?
            .into_iter()
            .find(|e| across(&body, e))
            .unwrap();
        let (t0, t1) = body.edge(edge).unwrap().certified().unwrap().params();
        body.split_edge(edge, geom::mid_param(t0, t1), tol())
            .unwrap();
    }
    let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("outer is a cycle");
    };
    let sides = body.loop_cycle(first).unwrap();
    // A null edge holds the sheet open, as in `island`.
    body.mev_null(
        MevSite::Fan {
            he1: first,
            he2: first,
        },
        crate::null::NewVertexSide::Above,
    )
    .unwrap();
    let rings: Vec<LoopKey> = points
        .iter()
        .map(|&p| ring_at(cfg, &mut body, face, wall, p))
        .collect();
    let from = |body: &Body<f64>, level: f64| {
        *sides
            .iter()
            .find(|&&he| {
                let p = body.half_edge_start_point(he).unwrap();
                (p.x - 0.5).abs() < 1e-9 && (p.y - level).abs() < 1e-9
            })
            .unwrap()
    };
    let (low, high) = (from(&body, 0.05), from(&body, 0.95));
    let ends = (on((0.5, 0.05)), on((0.5, 0.95)));
    let plane = plane_through(&mut body, ends);
    let made = body
        .mef(
            MefSite::Chords {
                he1: low,
                he2: high,
            },
            side((wall, plane), ends),
            FaceSurface::Shared {
                key: wall,
                sense: cfg.sense,
            },
            tol(),
        )
        .unwrap();
    let cycle = outer_cycle(&body, made.face)?.unwrap();
    let mut own = 0;
    for &he in &cycle {
        let kept = sides.contains(&he);
        assert_eq!(
            body.pcurve(he).is_some(),
            kept,
            "the wall's own sides hold their rows, and the chord has none yet"
        );
        own += usize::from(kept);
        if kept && held == Held::Description {
            body.detach_pcurve(he);
        }
    }
    assert_eq!(own, 3, "the piece holds three of the sheet's own sides");
    // What puts a side on a surface: its description there, or its row; and
    // neither where it is described on another and has none.
    for &he in cycle.iter().filter(|he| sides.contains(he)) {
        let curve = arc_curve(&body, he).unwrap();
        let on = |surface, row| CertifiedArc::of_side(curve, surface, row).is_some();
        let (row, mate) = (body.pcurve(he), body.mate(he).unwrap());
        assert_eq!(on(wall, None), held != Held::Row, "by its description");
        assert!(on(wall, row), "by either");
        assert!(!on(plane, None), "described elsewhere, with no row");
        if held == Held::Row {
            assert!(body.pcurve(mate).is_none(), "its twin's face holds none");
        }
    }
    let right = cycle
        .iter()
        .any(|&he| body.half_edge_start_point(he).unwrap().x > 0.6);
    ChordJoiner::new(band()).rehome_rings(
        &mut body,
        (face, outer),
        made.face,
        &super::StillToJoin::none(),
        tol(),
    )?;
    Ok(rings
        .into_iter()
        .map(|r| (body.get_loop(r).unwrap().face == made.face) == right)
        .collect())
}

/// **A bystander is placed beside the wall's own sides**: a chord from one
/// side of the sheet to the opposite one walls off a piece whose loop is the
/// chord and three of the sheet's own straight sides, on lines, and each
/// bystander goes to the half that it stands in, one a thousand ε off the
/// chord or off a side included. A side is read by its description in the wall's
/// chart or by its own row ([`CertifiedArc::of_side`]), so the homes are the same
/// where the body holds one of the two, and the chord, which has no row yet, by its
/// description as a section. *Breaks if* a wall's reader takes a spline alone, a
/// section alone, or the row of a side's twin.
#[test]
fn a_spline_wall_piece_with_the_walls_own_sides_places_its_bystanders() {
    let hair = 1e3 * tol().eps();
    let points = [
        (0.75, 0.5),
        (0.5 + hair, 0.31),
        (0.95 - hair, 0.62),
        (0.5 - hair, 0.31),
        (0.05 + hair, 0.62),
        (0.2, 0.05 + hair),
    ];
    let want = [true, true, true, false, false, false];
    // The two charts on which the sheet's boundary runs counterclockwise
    // about its face's normal, as a face's outer loop does.
    for (transposed, sense) in [(false, true), (true, false)] {
        let cfg = Cfg {
            transposed,
            sense: geom_brep::FaceSense::of_same_sense(sense),
        };
        for held in [Held::Both, Held::Description, Held::Row] {
            assert_eq!(
                halved(cfg, &points, held).unwrap(),
                want,
                "transposed {transposed}, sense {sense}, {held:?}"
            );
        }
    }
}
