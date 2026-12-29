//! **A round pipe cut across a smooth joint unites with the piece**: the wall
//! of one part and the far wall of the other end on the joint's circle and
//! share only the points where the cut crosses it. `κ_rel` is zero at two
//! points of a bend's joint and is not asked. The volumes are closed forms:
//! a section symmetric in the bend's plane sweeps its area times the length
//! of its centre's path.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_core::{Point2, Point3, RigidMotion, Tol, UnitVec3, Vec2};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use sweep::test_support::{brick, finished, revolved_about_y};
use sweep::{ExtrudeSide, Extrusion, PathLeg, Revolution, RevolveAxis, extrude, path_sweep};
use topo::boolean::RimDoor;
use topo::{
    AtRestBody, BooleanBody, BooleanDecision, BooleanError, BooleanErrorKind, BooleanResult,
    Coincide, DeclarationRead,
};

type Frame = RigidMotion<f64>;
type Solid = AtRestBody<f64>;

fn tol() -> Tol {
    Tol::witness()
}

fn shift(x: f64, y: f64, z: f64) -> Frame {
    Frame::world_at(Point3::new(x, y, z)).unwrap()
}

fn about_x(angle: f64) -> Frame {
    Frame::rotation(UnitVec3::exact_x(), angle).unwrap()
}

fn moved(body: Solid, by: Frame) -> Solid {
    body.moved_by(&topo::Isometry::Proper(by), tol()).unwrap()
}

/// A pipe of tube radius `r`, bored where it has a `bore`: a straight as long as `ring` up `z`, and a bend
/// of `angle` toward `+x` about an axis `ring` from the pipe's centre.
#[derive(Clone, Copy, Debug)]
struct Elbow {
    r: f64,
    bore: Option<f64>,
    ring: f64,
    angle: f64,
    /// Where the section's two arcs meet.
    split: f64,
    /// The whole pose turned about `x`.
    turned: f64,
}

const ELBOW: Elbow = Elbow {
    r: 0.25,
    bore: None,
    ring: 1.0,
    angle: 1.0,
    split: 0.0,
    turned: 0.0,
};

impl Elbow {
    /// The section swept along `legs`.
    fn swept(self, legs: &[PathLeg<f64>]) -> Solid {
        let round = |r: f64, bulge: f64| {
            let at = |a: f64| (Point2::new(r * a.cos(), r * a.sin()), bulge);
            bulge_loop(vec![at(self.split), at(self.split + PI)])
        };
        let mut loops = vec![round(self.r, 1.0)];
        loops.extend(self.bore.map(|r| round(r, -1.0)));
        let section = Profile::new(SketchPlane::xy(), loops)
            .validate(tol())
            .unwrap();
        path_sweep(&section, legs, tol()).unwrap().body
    }

    fn turn(self) -> PathLeg<f64> {
        PathLeg::Turn {
            axis: RevolveAxis {
                origin: Point2::new(self.ring, 0.0),
                dir: Vec2::new(0.0, 1.0),
            },
            angle: self.angle,
        }
    }

    fn body(self) -> Solid {
        let legs = [PathLeg::Line { length: self.ring }, self.turn()];
        moved(self.swept(&legs), about_x(self.turned))
    }

    /// The tool over `y > y0`, in tube radii, from `below` the joint to the
    /// plane through the bend's axis that leans `lean` past it: a cut of the
    /// bend in circles alone. `None` takes the whole length.
    fn tool(self, y0: f64, ends: Option<(f64, f64)>) -> Solid {
        let far = 20.0 * self.ring;
        let outline = match ends {
            None => vec![(-far, -far), (far, -far), (far, far), (-far, far)],
            Some((below, lean)) => {
                let tip = |x: f64| self.ring + (self.ring - x) * lean.tan();
                let (x0, x1, low) = (-2.0 * self.r, 2.0 * self.r, self.ring - below * self.r);
                vec![(x0, low), (x1, low), (x1, tip(x1)), (x0, tip(x0))]
            }
        };
        let outline = outline.into_iter().map(|(x, z)| (Point2::new(x, z), 0.0));
        // Drawn in `x` and `z`, and extruded toward `-y`.
        let at = shift(0.0, 3.0 * self.r, 0.0)
            .compose(about_x(FRAC_PI_2))
            .unwrap();
        let drawn = Profile::new(
            SketchPlane::from_frame(at),
            vec![bulge_loop(outline.collect())],
        );
        let depth = Extrusion::Distance {
            depth: (3.0 - y0) * self.r,
            side: ExtrudeSide::Along,
            slide: None,
        };
        let body = extrude(&drawn.validate(tol()).unwrap(), depth, tol())
            .unwrap()
            .body;
        moved(body, about_x(self.turned))
    }

    fn volume(self) -> f64 {
        PI * self.r * self.r * self.ring * (1.0 + self.angle)
    }

    /// What of the elbow [`Self::tool`] holds.
    fn held(self, y0: f64, ends: Option<(f64, f64)>) -> f64 {
        let area = self.r * self.r * (y0.acos() - y0 * (1.0 - y0 * y0).sqrt());
        area * match ends {
            None => self.ring * (1.0 + self.angle),
            Some((below, lean)) => below * self.r + self.ring * lean,
        }
    }
}

fn built(what: &str, got: Result<BooleanResult<f64>, BooleanError>) -> BooleanBody<f64> {
    match got {
        Ok(BooleanResult::Body(b)) => b,
        Ok(BooleanResult::Empty) => panic!("{what}: empty"),
        Err(e) => panic!("{what}: {e:?}"),
    }
}

/// `got` is one valid solid of volume `want`.
fn holds(what: &str, got: &BooleanBody<f64>, want: f64) {
    assert_eq!(got.body.solids().count(), 1, "{what}: one solid");
    assert_eq!(
        topo::validate_geometric(&got.body, tol()),
        Ok(()),
        "{what}: tier 3"
    );
    assert_eq!(
        topo::validate_pseudomanifold(&got.body, got.contacts(), tol()),
        Ok(()),
        "{what}: tier 3′"
    );
    let v = topo::test_support::pinned_volume(what, &got.body, tol());
    assert!(
        (v.volume - want).abs() <= v.volume_pad + 1e-10 * want,
        "{what}: volume {} against {want}",
        v.volume
    );
}

/// `body` less `tool` and the two's common part unite again in either order,
/// and once more after a second cut.
fn parts_unite(what: &str, body: &Solid, tool: &Solid, [whole, held]: [f64; 2]) {
    let cut = built(what, topo::subtract(body, tool, tol()));
    let met = built(what, topo::intersect(body, tool, tol()));
    holds(&format!("{what}, cut"), &cut, whole - held);
    holds(&format!("{what}, met"), &met, held);
    let (cut, met) = (cut.body, met.body);
    for (order, a, b) in [("cut first", &cut, &met), ("met first", &met, &cut)] {
        let what = format!("{what}, {order}");
        let one = built(&what, topo::union(a, b, tol()));
        holds(&what, &one, whole);
        let again = built(&what, topo::subtract(&one.body, tool, tol()));
        holds(&format!("{what}, cut again"), &again, whole - held);
        let twice = built(&what, topo::union(&met, &again.body, tol()));
        holds(&format!("{what}, united twice"), &twice, whole);
    }
}

/// Cut lengthwise at two depths, and notched over the joint at two. The
/// section's arcs meet off the cut and off every point the bend's curvature
/// is zero at, and the pose is turned.
#[test]
fn an_elbow_unites_with_what_is_cut_from_it() {
    let elbow = Elbow {
        split: 1.1,
        turned: 0.7,
        ..ELBOW
    };
    let body = elbow.body();
    let notch = Some((0.8, 0.8 * elbow.r / elbow.ring));
    for (y0, ends) in [(0.4, None), (0.0, None), (0.4, notch), (-0.3, notch)] {
        let what = format!("y > {y0}, {ends:?}");
        let volumes = [elbow.volume(), elbow.held(y0, ends)];
        parts_unite(&what, &body, &elbow.tool(y0, ends), volumes);
    }
}

/// **Cut across the bend's plane instead of along it**, on the bend's inner
/// side and on its outer. The plane misses the hole of the bend's torus, so the
/// edge it leaves on the bend is a fitted one, and it ends on the joint where
/// the straight's own cut edge does.
#[test]
fn an_elbow_cut_on_one_side_of_its_bend_unites() {
    let elbow = ELBOW;
    let body = elbow.body();
    let r = elbow.r;
    let below = 0.2;
    // What the plane leaves of the bend toward its axis, by Simpson's rule
    // over the turn: at the angle `t` it cuts the section along the line `s = c`
    // of its own bend radius `ring - s`, and beyond it is the segment's area
    // times `ring` less its first moment.
    let area = |c: f64| r * r * (c / r).acos() - c * (r * r - c * c).sqrt();
    let bent = 0.2_f64;
    let over = |x0: f64| {
        let at = |t: f64| {
            let c = elbow.ring - (elbow.ring - x0) / t.cos();
            elbow.ring * area(c) - 2.0 / 3.0 * (r * r - c * c).powf(1.5)
        };
        let n = 200_u32;
        let h = bent / f64::from(n);
        let inner = (1..n).map(|i| f64::from(2 + 2 * (i % 2)) * at(f64::from(i) * h));
        (at(0.0) + at(bent) + inner.sum::<f64>()) * h / 3.0
    };
    for (side, x0) in [(1.0, 0.1), (-1.0, 0.1), (1.0, 0.0)] {
        let x = side * x0;
        let toward = area(x) * below + over(x);
        let all = PI * r * r * (below + elbow.ring * bent);
        let held = if side > 0.0 { toward } else { all - toward };
        // The tool ends in a plane through the bend's axis.
        let tip = |x: f64| elbow.ring + (elbow.ring - x) * bent.tan();
        let (low, out) = (elbow.ring - below, side * 2.0 * r);
        let mut outline = vec![(x, low), (out, low), (out, tip(out)), (x, tip(x))];
        if side < 0.0 {
            outline.reverse();
        }
        let outline = outline.into_iter().map(|(x, z)| (Point2::new(x, z), 0.0));
        let at = shift(0.0, 1.0, 0.0).compose(about_x(FRAC_PI_2)).unwrap();
        let drawn = Profile::new(
            SketchPlane::from_frame(at),
            vec![bulge_loop(outline.collect())],
        );
        let depth = Extrusion::Distance {
            depth: 2.0,
            side: ExtrudeSide::Along,
            slide: None,
        };
        let tool = extrude(&drawn.validate(tol()).unwrap(), depth, tol()).unwrap();
        let what = format!("{side} x > {x0}");
        let cut = built(&what, topo::subtract(&body, &tool.body, tol()));
        let met = built(&what, topo::intersect(&body, &tool.body, tol()));
        holds(&format!("{what}, cut"), &cut, elbow.volume() - held);
        holds(&format!("{what}, met"), &met, held);
        for (order, a, b) in [("cut first", &cut, &met), ("met first", &met, &cut)] {
            let one = built(&what, topo::union(&a.body, &b.body, tol()));
            holds(&format!("{what}, {order}"), &one, elbow.volume());
        }
    }
}

/// **A slab out of the middle of a bored elbow**: some pairs of walls share
/// none of the joint, where nothing is glued whatever the carriers' bend.
#[test]
fn a_bored_elbow_unites_with_the_slab_out_of_its_middle() {
    let elbow = Elbow {
        bore: Some(0.2),
        split: 0.3,
        ..ELBOW
    };
    let (y0, y1) = (-0.05_f64, 0.0875);
    let body = elbow.body();
    let slab = brick::<f64>((-9.0, 9.0), (y0, y1), (-9.0, 9.0), tol());
    let slab = finished("the slab", slab, tol());
    let over = |r: f64, y: f64| r * r * (y / r).acos() - y * (r * r - y * y).sqrt();
    let ring = |y| over(0.25, y) - over(0.2, y);
    let long = elbow.ring * (1.0 + elbow.angle);
    let held = (ring(y0) - ring(y1)) * long;
    let whole = PI * (0.25 * 0.25 - 0.2 * 0.2) * long;
    let cut = built("cut", topo::subtract(&body, &slab, tol())).body;
    let met = built("met", topo::intersect(&body, &slab, tol())).body;
    for (part, want) in [(&cut, whole - held), (&met, held)] {
        let v = topo::test_support::pinned_volume("a part", part, tol()).volume;
        assert!((v - want).abs() < 1e-9, "{v} against {want}");
    }
    for (order, a, b) in [("cut first", &cut, &met), ("met first", &met, &cut)] {
        holds(order, &built(order, topo::union(a, b, tol())), whole);
    }
}

/// **What the glue door reads of each pair of a pipe's walls on its joint**:
/// a junction where they share points of it, and nothing glued where they
/// share none.
#[test]
fn walls_that_share_points_of_a_joint_are_a_junction_there() {
    let (body, tool) = (ELBOW.body(), ELBOW.tool(0.4, None));
    let cut = built("cut", topo::subtract(&body, &tool, tol())).body;
    let met = built("met", topo::intersect(&body, &tool, tol())).body;
    let walls = |a, b| -> Vec<RimDoor> {
        use geom::SurfaceKind::{Cylinder, Torus};
        (topo::boolean::rim_door(a, b, tol()).into_iter())
            .filter(|(kinds, _)| matches!(kinds, (Cylinder, Torus) | (Torus, Cylinder)))
            .map(|(_, door)| door)
            .collect()
    };
    // The piece's one arc lies on the half `y > 0`, and the cut's walls are
    // that half less it and the other half, which the piece touches nowhere.
    let count = |doors: &[RimDoor], of| doors.iter().filter(|&&door| door == of).count();
    for doors in [walls(&cut, &met), walls(&met, &cut)] {
        let read = [RimDoor::Junction, RimDoor::Unrouted].map(|of| count(&doors, of));
        assert_eq!(read, [2, doors.len() - 2], "{doors:?}");
    }
}

/// **A union of three parts, each of them last in turn**: the elbow less two tools on two
/// sides of its plane, and the two pieces.
#[test]
fn an_elbow_in_three_parts_unites_whichever_comes_last() {
    let body = ELBOW.body();
    let near = ELBOW.tool(0.4, None);
    let far = moved(ELBOW.tool(-3.0, None), shift(0.0, -3.3 * ELBOW.r, 0.0));
    let rest = built("less one", topo::subtract(&body, &near, tol())).body;
    let parts = [
        built("one", topo::intersect(&body, &near, tol())).body,
        built("two", topo::intersect(&rest, &far, tol())).body,
        built("rest", topo::subtract(&rest, &far, tol())).body,
    ];
    // Either order of each first pair is the rows' above.
    for order in [[0, 1, 2], [1, 2, 0], [2, 0, 1]] {
        let members: Vec<topo::NaryMember<'_, f64>> = (order.into_iter().zip(0..))
            .map(|(i, rank)| topo::NaryMember {
                body: &parts[i],
                rank,
            })
            .collect();
        let run = topo::nary_boolean(
            topo::NaryOp::Union,
            &members,
            topo::SweepStrategy::Realized,
            tol(),
        );
        assert!(
            matches!(run.end, topo::NaryEnd::Built),
            "{order:?}: {:?}",
            run.end
        );
        let folded = order[1..].iter().fold(parts[order[0]].clone(), |one, &i| {
            let made = built(&format!("{order:?}"), topo::union(&one, &parts[i], tol()));
            made.body
        });
        let v = topo::test_support::pinned_volume("the three", &folded, tol()).volume;
        assert!((v - ELBOW.volume()).abs() < 1e-9, "{order:?}: {v}");
    }
}

/// **A piece moved within the band of its place refuses.** The joint's circle
/// is then two circles in band of one, and no reading says that they are one.
#[test]
fn a_piece_moved_within_the_band_refuses() {
    let (body, tool) = (ELBOW.body(), ELBOW.tool(0.4, None));
    let cut = built("cut", topo::subtract(&body, &tool, tol())).body;
    let met = built("met", topo::intersect(&body, &tool, tol())).body;
    let by = 3.0 * tol().eps();
    for (x, z) in [(by, 0.0), (0.0, by), (-by, 0.0)] {
        let met = moved(met.clone(), shift(x, 0.0, z));
        for (a, b) in [(&cut, &met), (&met, &cut)] {
            let got = topo::union(a, b, tol());
            let Err(BooleanError::Escalated(read)) = &got else {
                panic!("moved by ({x:e}, {z:e}): {got:?}");
            };
            let two = BooleanDecision::Coincidence(Coincide::Rim, DeclarationRead::Moot);
            assert_eq!(read.decision(), two, "moved by ({x:e}, {z:e})");
        }
    }
}

/// **Two arcs of a joint that stop within the band of each other are not read
/// as sharing none of it**: the walls refuse, and are not left unglued.
#[test]
fn walls_whose_arcs_stop_in_band_of_each_other_refuse() {
    let body = ELBOW.body();
    let apart = 0.4 + 3.0 * tol().eps() / ELBOW.r;
    let cut = built(
        "cut",
        topo::subtract(&body, &ELBOW.tool(apart, None), tol()),
    );
    let met = built("met", topo::intersect(&body, &ELBOW.tool(0.4, None), tol()));
    for (a, b) in [(&cut.body, &met.body), (&met.body, &cut.body)] {
        let doors = topo::boolean::rim_door(a, b, tol());
        let walls = doors.iter().filter(|(kinds, _)| {
            use geom::SurfaceKind::{Cylinder, Torus};
            matches!(kinds, (Cylinder, Torus) | (Torus, Cylinder))
        });
        let walls: Vec<_> = walls.map(|&(_, door)| door).collect();
        assert_eq!(walls, [RimDoor::Refused(BooleanErrorKind::Escalated); 2]);
    }
}

/// **A joint whose curvature is clear all round reads as before**: a rod with
/// a ball's end, cut off its axis. One part less the
/// other is itself, and the two have nothing in common.
#[test]
fn a_rod_with_a_ball_end_unites_with_what_is_cut_from_it() {
    let rod = revolved_about_y(
        vec![
            (Point2::new(0.0, -1.0), 0.0),
            (Point2::new(1.0, -1.0), 0.0),
            (Point2::new(1.0, 0.0), (PI / 8.0).tan()),
            (Point2::new(0.0, 1.0), 0.0),
        ],
        Revolution::Full,
        tol(),
    );
    let rod = finished("the rod", rod, tol());
    let x0 = 0.3_f64;
    let tool = brick::<f64>((x0, 9.0), (-9.0, 9.0), (-9.0, 9.0), tol());
    let segment = x0.acos() - x0 * (1.0 - x0 * x0).sqrt();
    let cap = PI * (1.0 - x0).powi(2) * (2.0 + x0) / 3.0;
    let volumes = [PI + 2.0 / 3.0 * PI, segment + 0.5 * cap];
    let tool = finished("the tool", tool, tol());
    parts_unite("the rod", &rod, &tool, volumes);
    let cut = built("cut", topo::subtract(&rod, &tool, tol())).body;
    let met = built("met", topo::intersect(&rod, &tool, tol())).body;
    let [whole, held] = volumes;
    for (a, b, left) in [(&cut, &met, whole - held), (&met, &cut, held)] {
        let less = built("one less the other", topo::subtract(a, b, tol()));
        holds("one part less the other", &less, left);
        let common = topo::intersect(a, b, tol());
        assert!(matches!(common, Ok(BooleanResult::Empty)), "{common:?}");
    }
}

/// **Two walls that share points of a joint and cross farther on are a
/// junction there, and the union refuses at the crossing**: a bend of 5.6 rad comes back through its own
/// straight, whose walls it leaves over the other half of the joint. The two
/// parts overlap, so a body of their two volumes would be wrong. An edge of one
/// goes through the other's wall, which has no reading.
#[test]
fn walls_that_share_points_of_a_joint_and_cross_farther_on_refuse() {
    let curl = Elbow {
        r: 0.8,
        bore: None,
        ring: 2.0,
        angle: 5.6,
        split: 0.4,
        turned: 0.0,
    };
    let straight = curl.swept(&[PathLeg::Line { length: 4.0 }]);
    let straight = moved(straight, shift(0.0, 0.0, -4.0));
    let bend = curl.swept(&[curl.turn()]);
    let side = |y: (f64, f64), z| {
        let block = brick::<f64>((-1.6, 1.6), y, z, tol());
        finished("the side", block, tol())
    };
    // Beside the joint each keeps the half that the other does not.
    let straight = topo::subtract(&straight, &side((0.2, 4.0), (-0.4, 2.0)), tol());
    let straight = built("the straight", straight).body;
    let bend = topo::subtract(&bend, &side((-4.0, 0.2), (-2.0, 0.4)), tol());
    let bend = built("the bend", bend).body;
    let shared = topo::boolean::rim_door(&straight, &bend, tol());
    let junctions = shared.iter().filter(|(_, door)| *door == RimDoor::Junction);
    assert_eq!(junctions.count(), 2, "{shared:?}");
    for (a, b) in [(&straight, &bend), (&bend, &straight)] {
        let got = topo::union(a, b, tol());
        assert!(
            matches!(got, Err(BooleanError::CurvedPierceUnsupported { .. })),
            "{got:?}"
        );
    }
}
