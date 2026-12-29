//! **The axial door chooses a moved cone's section with a moved cap once
//! for the pair** (`docs/DESIGN.md`, `[one-way.region]`), so two edges on
//! the pair hold parts of one curve wherever each stands from the apex.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::charts::charts;
use geom::{Curve3, Surface};
use geom_brep::{PlaneConeSection, Reach, SectionError};
use geom_core::{Band, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{brick, finished, revolved_about_y};
use topo::{AtRestBody, Body, ChartMove, EdgeKey, ReplaceFaceError, SurfaceKey};

/// A frustum with its apex at the origin and its axis `+y`, a flat along it
/// at `x = flat`, and a notch that breaks the flat in two: two edges between
/// the wall and the flat on each side of it.
struct Flatted {
    /// The cone's `tan α`.
    tan: f64,
    /// The stations of the frustum's two ends, and of the notch's two walls.
    ends: (f64, f64),
    notch: (f64, f64),
    /// How far the flat stands off the axis, and the notch's floor past it.
    flat: f64,
    floor: f64,
}

/// A slim one, whose near edges start a quarter as far out as the far ones end.
const SLIM: Flatted = Flatted {
    tan: 1.0 / 50.0,
    ends: (5.0, 20.0),
    notch: (10.0, 11.0),
    flat: 0.08,
    floor: -0.05,
};

/// Where the charts move: the flat to `gap` off the axis, the wall until its
/// apex stands `short` before the near end's old station, and the near end
/// to `near`.
struct Moves {
    gap: f64,
    short: f64,
    near: f64,
}

impl Flatted {
    fn body(&self, tol: Tol) -> AtRestBody<f64> {
        let (y0, y1) = self.ends;
        let wide = 2.0 * y1 * self.tan + 1.0;
        let frustum = revolved_about_y(
            vec![
                (Point2::new(0.0, y0), 0.0),
                (Point2::new(y0 * self.tan, y0), 0.0),
                (Point2::new(y1 * self.tan, y1), 0.0),
                (Point2::new(0.0, y1), 0.0),
            ],
            Revolution::Full,
            tol,
        );
        let plane =
            topo::test_support::split_plane(Point3::new(self.flat, 0.0, 0.0), Vec3::unit_x(), tol);
        let split = topo::splitting::split(&finished("the frustum", frustum, tol), &plane, tol)
            .expect("the flat cuts");
        let topo::splitting::SplitPart::Body(cut) = split.below else {
            panic!("the axis' side of the flat carries material");
        };
        let tool: Body<f64> = brick((self.floor, wide), self.notch, (-wide, wide), tol);
        let notched =
            topo::subtract(&cut, &finished("the notch", tool, tol), tol).expect("the notch cuts");
        notched
            .body()
            .expect("the notch leaves material")
            .body
            .clone()
    }

    /// `operand`, this frustum's body, with its charts moved.
    fn moved(
        &self,
        operand: &AtRestBody<f64>,
        to: &Moves,
        tol: Tol,
    ) -> Result<Body<f64>, ReplaceFaceError<f64>> {
        let sin = self.tan / f64::sqrt(1.0 + self.tan * self.tan);
        let mut body: Body<f64> = operand.clone().into_body();
        let moves: Vec<ChartMove<f64>> = charts(&body)
            .into_iter()
            .map(|faces| {
                let distance = match body.face_surface(faces[0]).unwrap() {
                    Surface::Cone(_) => -(self.ends.0 - to.short) * sin,
                    Surface::Plane { frame } => {
                        let (at, n) = (frame.origin(), frame.axis());
                        if n.x.abs() > 0.5 && (at.x - self.flat).abs() < 1e-3 {
                            (to.gap - self.flat) * n.x
                        } else if n.y.abs() > 0.5 && (at.y - self.ends.0).abs() < 1e-3 {
                            (to.near - self.ends.0) * n.y
                        } else {
                            0.0
                        }
                    }
                    other => panic!("FIXTURE: a wall that is a {:?}", other.kind()),
                };
                ChartMove { faces, distance }
            })
            .collect();
        let band = Band::linear(tol).unwrap();
        topo::offset_charts_together(&mut body, &moves, band, tol).map(|_| body)
    }

    /// The four edges of `operand`'s wall and flat, nearest the apex first,
    /// and what the two charts, moved, meet in over each alone.
    fn alone(
        &self,
        operand: &AtRestBody<f64>,
        to: &Moves,
        band: Band,
    ) -> Vec<Result<PlaneConeSection<f64>, SectionError>> {
        let sin = self.tan / f64::sqrt(1.0 + self.tan * self.tan);
        let [(_, wall), (_, flat)] = pair(operand, self.flat);
        let Surface::Plane { frame } = &flat else {
            unreachable!("`pair` finds a plane")
        };
        let toward = frame.axis().x;
        let moved = |chart: &Surface<f64>, distance: f64| {
            geom_brep::offset_surface(chart, distance, band).expect("the chart offsets")
        };
        let cone = moved(&wall, -(self.ends.0 - to.short) * sin);
        let cap = moved(&flat, (to.gap - self.flat) * toward);
        let edges = on_the_pair(operand, self.flat);
        assert_eq!(edges.len(), 4, "FIXTURE: the notch parts each side's edge");
        edges
            .iter()
            .map(|e| {
                let reach = Reach::of_span(&e.carrier, e.span).expect("the edge has a cover");
                geom_brep::plane_cone_section(&cap, &cone, &reach, band)
            })
            .collect()
    }
}

/// The wall, and the plane across `x` nearest `x = at`.
fn pair(body: &Body<f64>, at: f64) -> [(SurfaceKey, Surface<f64>); 2] {
    let of = |want: &dyn Fn(&Surface<f64>) -> bool| {
        body.described_surfaces()
            .find(|(_, s)| want(s))
            .map(|(k, s)| (k, s.clone()))
            .expect("the body wears the chart")
    };
    [
        of(&|s| matches!(s, Surface::Cone(_))),
        of(&|s| {
            matches!(s, Surface::Plane { frame }
                if frame.axis().x.abs() > 0.5 && (frame.origin().x - at).abs() < 1e-3)
        }),
    ]
}

/// An edge, its curve over its span, and the station of its middle.
struct PairEdge {
    key: EdgeKey,
    carrier: Curve3<f64>,
    span: (f64, f64),
    y: f64,
}

/// The edges between the wall and the flat at `x = at`, nearest the apex
/// first.
fn on_the_pair(body: &Body<f64>, at: f64) -> Vec<PairEdge> {
    let [(wall, _), (flat, _)] = pair(body, at);
    let mut edges: Vec<_> = body
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let worn = topo::edge_faces(body, e).map(|f| body.get_face(f).unwrap().surface);
            worn == [wall, flat] || worn == [flat, wall]
        })
        .map(|key| {
            let curve = body
                .get_curve_geom(body.get_edge(key).unwrap().curve)
                .and_then(topo::CurveGeom::certified)
                .expect("a certified edge");
            let (t0, t1) = curve.params();
            let carrier = curve.carrier().clone();
            let y = carrier.mid_point(t0, t1).y;
            PairEdge {
                key,
                carrier,
                span: (t0, t1),
                y,
            }
        })
        .collect();
    edges.sort_by(|a, b| a.y.total_cmp(&b.y));
    edges
}

/// The four edges of the moved body are arcs of the one hyperbola that the
/// moved wall and flat meet in, and the body finishes. Three points of each
/// lie on both charts to `ε/8`, where a ruling through the apex runs along
/// the axis' own plane, `|gap|` off the flat.
fn takes_the_hyperbola(shape: &Flatted, body: Body<f64>, to: &Moves, tol: Tol) {
    let (gap, apex) = (to.gap, shape.ends.0 - to.short);
    let cos = 1.0 / f64::sqrt(1.0 + shape.tan * shape.tan);
    let moved = on_the_pair(&body, gap);
    assert_eq!(moved.len(), 4, "gap {gap:e}: the pair keeps its edges");
    for edge in &moved {
        for part in [0.0, 0.5, 1.0] {
            let at = edge
                .carrier
                .eval(edge.span.0 + part * (edge.span.1 - edge.span.0));
            let off_wall = (at.x.hypot(at.z) - (at.y - apex) * shape.tan) * cos;
            assert!(
                (at.x - gap).abs() < tol.eps() / 8.0 && off_wall.abs() < tol.eps() / 8.0,
                "gap {gap:e}: {:?} at {at:?} is on the hyperbola, off the flat by {:e} and off \
                 the wall by {off_wall:e}",
                edge.key,
                at.x - gap
            );
        }
    }
    topo::finish(topo::Built::of(body), tol)
        .unwrap_or_else(|e| panic!("gap {gap:e}: the moved body finishes, got {e:?}"));
}

/// Whether the reading takes the two rulings.
fn rulings(read: &Result<PlaneConeSection<f64>, SectionError>) -> bool {
    matches!(read, Ok(PlaneConeSection::ApexLinePair { .. }))
}

/// Whether the reading takes the hyperbola.
fn hyperbola(read: &Result<PlaneConeSection<f64>, SectionError>) -> bool {
    matches!(read, Ok(PlaneConeSection::OpenConic(_)))
}

/// **Two edges on one cone and one cap hold one choice.** The wall moves
/// inward until its apex stands `20·ε` short of the near edges' nearer
/// ends, and the flat until it stands `±0.8·ε` off the axis. The moved
/// pair meets in a hyperbola whose branches start `0.8·ε/sin α = 40·ε`
/// from the apex. Read over a near edge alone the two rulings through the
/// apex miss it by more than the band, and over a far edge alone they
/// stand within ε of it. The pair is read over all four edges, and takes
/// the hyperbola.
///
/// Red where the door reads each edge over its own cover: the far edges
/// take the rulings.
#[test]
fn two_edges_at_different_reaches_of_the_apex_take_one_section() {
    let tol = Tol::witness();
    let (eps, band) = (tol.eps(), Band::linear(tol).unwrap());
    let operand = SLIM.body(tol);
    for gap in [0.8 * eps, -0.8 * eps] {
        let to = Moves {
            gap,
            short: 20.0 * eps,
            near: 6.0,
        };
        let alone = SLIM.alone(&operand, &to, band);
        assert!(
            alone[..2].iter().all(hyperbola) && alone[2..].iter().all(rulings),
            "FIXTURE, gap {gap:e}: read alone, the near edges take the hyperbola and the far \
             ones the rulings, got {alone:?}"
        );
        let body = SLIM
            .moved(&operand, &to, tol)
            .unwrap_or_else(|e| panic!("gap {gap:e}: the charts move, got {e:?}"));
        takes_the_hyperbola(&SLIM, body, &to, tol);
    }
}

/// **A pair can be undecided where each of its edges is decided.** The
/// reading sums how far the rulings miss the hyperbola, most at the near
/// edges, and a rounding levered at the far ones. On this steep, long
/// frustum the near edges alone read the first just under ε, and the far
/// ones' rounding carries the pair's sum past it at the least ε the tree
/// runs at. The door refuses: no one curve is shown to stand for all four.
/// The refusal carries the apex's reading, and says that it is the pair's.
///
/// At a wider ε the rounding is nothing beside it, and the pair takes the
/// rulings.
#[test]
fn a_pair_whose_reading_is_in_band_refuses_where_each_edge_reads_alone() {
    let tol = Tol::witness();
    let (eps, band) = (tol.eps(), Band::linear(tol).unwrap());
    let steep = Flatted {
        tan: 1.0,
        ends: (0.5, 20.5),
        notch: (1.5, 2.5),
        flat: 0.15,
        floor: -0.825,
    };
    let to = Moves {
        gap: 0.8 * eps,
        short: 3.0 * eps,
        near: 1.0,
    };
    let operand = steep.body(tol);
    let alone = steep.alone(&operand, &to, band);
    assert!(
        alone.iter().all(rulings),
        "FIXTURE: read alone, each edge takes the rulings, got {alone:?}"
    );
    let moved = steep.moved(&operand, &to, tol);
    if test_utils::kernel_limit::at_row(eps, &[test_utils::least_eps()]) {
        let refused = moved.expect_err("the pair's reading is in band");
        assert!(
            matches!(
                &refused,
                ReplaceFaceError::EdgeSection {
                    verdict: topo::SectionVerdict::Closed(SectionError::ApexStandOff(_)),
                    ..
                }
            ),
            "the refusal carries the apex's reading, got {refused:?}"
        );
        let said = refused.to_string();
        assert!(
            said.contains("how near its apex the conical face meets the flat one")
                && said.contains("read over all their edges together, is undecided"),
            "the refusal says whose reading it is, and of what: {said}"
        );
        return;
    }
    let body = moved.unwrap_or_else(|e| panic!("the charts move, got {e:?}"));
    let edges = on_the_pair(&body, to.gap);
    assert!(
        edges.len() == 4
            && edges
                .iter()
                .all(|e| matches!(e.carrier, Curve3::Line { .. })),
        "the four edges take the rulings"
    );
    topo::finish(topo::Built::of(body), tol).expect("the moved body finishes");
}

/// **A far edge in band does not refuse a pair that its near edges decide.**
/// At the least ε the tree runs at, the far edges of this long frustum read
/// in band alone, their rounding levered at its far end. The near edges
/// alone take the hyperbola, whose parting from the rulings is past the band
/// there, and so does the pair.
///
/// At a wider ε the far edges alone read the rulings, and the pair still
/// takes the hyperbola.
#[test]
fn a_pair_that_its_near_edges_decide_takes_the_hyperbola() {
    let tol = Tol::witness();
    let (eps, band) = (tol.eps(), Band::linear(tol).unwrap());
    let long = Flatted {
        ends: (5.0, 100.0),
        ..SLIM
    };
    let to = Moves {
        gap: 0.95 * eps,
        short: 20.0 * eps,
        near: 6.0,
    };
    let operand = long.body(tol);
    let alone = long.alone(&operand, &to, band);
    let least = test_utils::kernel_limit::at_row(eps, &[test_utils::least_eps()]);
    assert!(
        alone[..2].iter().all(hyperbola)
            && alone[2..].iter().all(|read| if least {
                matches!(read, Err(SectionError::ApexStandOff(_)))
            } else {
                rulings(read)
            }),
        "FIXTURE: read alone, the near edges take the hyperbola and the far ones do not, got \
         {alone:?}"
    );
    let body = long
        .moved(&operand, &to, tol)
        .unwrap_or_else(|e| panic!("the charts move, got {e:?}"));
    takes_the_hyperbola(&long, body, &to, tol);
}
