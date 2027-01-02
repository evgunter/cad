//! Rows of the reading itself, on walls fitted as `sweep::screw_sweep` fits
//! them: that door refuses the sections whose walls meet, so what must stay
//! unanswered is built here. The bodies are `sweep`'s
//! (`a_threads_walls_are_answered_by_their_section`).

use geom::surfaces::screw_fit::{self, FlatFit};
use geom::{ApproxSurface, Curve3, Frame, Screw, SweptByScrew};
use geom_core::{Point3, Size, Tol, UnitVec3, Vec3};

use super::*;

/// M6 x 1: the major radius, the climb and the depth of the thread.
pub(super) const R: f64 = 3.0e-3;
pub(super) const P: f64 = 1.0e-3;
pub(super) const DEPTH: f64 = 0.541_265_877e-3;

pub(super) fn tol() -> Tol {
    Tol::witness()
}

pub(super) fn band() -> Band {
    Band::linear(tol()).unwrap()
}

pub(super) type Piece = (Curve3<f64>, (f64, f64));

/// The line from `(r, z)` to `(s, y)` in the half-plane of `x` and the axis.
pub(super) fn line((r, z): (f64, f64), (s, y): (f64, f64)) -> Piece {
    let (from, by) = (Point3::new(r, 0.0, z), Vec3::new(s - r, 0.0, y - z));
    let long = by.norm();
    let way = UnitVec3::new(by, geom_core::test_support::StandIn::Reading, band()).unwrap();
    (Curve3::line(from, way), (0.0, long))
}

/// The arc about `(r, z)` in that half-plane, `t` turning from the way out of
/// the axis up it.
fn arc((r, z): (f64, f64), radius: f64, span: (f64, f64)) -> Piece {
    let frame = Frame::new(Point3::new(r, 0.0, z), -Vec3::unit_y(), Vec3::unit_x());
    let circle = geom::Circle::new(frame, Size::fixture(radius));
    (Curve3::Circle(circle), span)
}

/// The closed or running outline through `at`, each corner to the next.
pub(super) fn outline(at: &[(f64, f64)]) -> Vec<Piece> {
    at.windows(2).map(|w| line(w[0], w[1])).collect()
}

/// One climb of an M6 x 1 thread.
pub(super) fn m6() -> Vec<Piece> {
    let low = R - DEPTH;
    let at = [(R, 0.0), (R, 0.125), (low, 0.4375), (low, 0.6875), (R, 1.0)];
    outline(&at.map(|(r, h)| (r, h * P)))
}

/// `section`'s walls moved to a frame that is no coordinate one, off the
/// origin: its numbers round, and its vectors are square only as far as they do.
pub(super) fn leaning(section: &[Piece]) -> (Frame<f64>, Vec<Piece>) {
    let (u, w) = (
        Vec3::new(2.0, 1.0, -2.0) / 3.0,
        Vec3::new(2.0, -2.0, 1.0) / 3.0,
    );
    let frame = Frame::new(Point3::new(0.11, -0.07, 0.05), w, u);
    let motion = frame.motion();
    let moved = section.iter().map(|(curve, span)| {
        let curve = match curve {
            Curve3::Line(line) => {
                let way = UnitVec3::new(
                    motion.transform_vec(line.dir.get()),
                    geom_core::test_support::StandIn::Reading,
                    band(),
                );
                Curve3::line(motion.transform_point(line.origin), way.unwrap())
            }
            Curve3::Circle(circle) => {
                let at = circle.frame().moved(&motion);
                Curve3::Circle(geom::Circle::new(at, Size::fixture(circle.radius())))
            }
            _ => panic!("a section of lines and arcs"),
        };
        (curve, *span)
    });
    (frame, moved.collect())
}

/// Which curves of a section are held to the next in one point.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Joined {
    None,
    /// Each to the next.
    Chain,
    /// The last to the first too, as it stands or one climb on.
    Round,
}

/// The walls that `climb` sweeps from `section` through `turns`, about the
/// world's own `z`.
pub(super) fn swept(
    section: &[Piece],
    climb: f64,
    turns: f64,
    joined: Joined,
) -> Vec<ApproxSurface<f64>> {
    let upright = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    swept_about((upright, section), climb, turns, joined)
}

/// The walls that `climb` sweeps from a section about `frame`'s axis.
pub(super) fn swept_about(
    (frame, section): (Frame<f64>, &[Piece]),
    climb: f64,
    turns: f64,
    joined: Joined,
) -> Vec<ApproxSurface<f64>> {
    let screw = Screw { frame, climb };
    let rise = climb.abs() * turns;
    let stated: Vec<_> = section
        .iter()
        .map(|(curve, span)| SweptByScrew {
            screw,
            curve: curve.clone(),
            span: *span,
            rise,
        })
        .collect();
    let mut fits: Vec<FlatFit<f64>> = stated
        .iter()
        .map(|s| screw_fit::fit_section(s, tol()).unwrap())
        .collect();
    let starts: Vec<_> = fits.iter().map(|f| f.ends()[0]).collect();
    let n = fits.len();
    for (j, fit) in fits.iter_mut().enumerate() {
        let on = joined == Joined::Round || joined == Joined::Chain && j + 1 < n;
        if on {
            *fit = fit.clone().between([starts[j], starts[(j + 1) % n]]);
        }
    }
    let far = fits.iter().map(FlatFit::reach).fold(0.0, f64::max);
    let spans = screw_fit::turn_spans(&screw, rise, far, tol()).unwrap();
    stated
        .iter()
        .zip(&fits)
        .map(|(s, fit)| ApproxSurface::new(screw_fit::wall(s, fit, spans).unwrap()))
        .collect()
}

/// `wall` with the pole `(along, up)` of its net moved out by `by`.
fn with_a_pole_moved(
    wall: &ApproxSurface<f64>,
    (along, up): (usize, usize),
    by: f64,
) -> ApproxSurface<f64> {
    let mut spec = wall.spec();
    let fit = &spec.fit;
    let mut net = fit.control().to_vec();
    let p = &mut net[along * fit.control_counts().1 + up];
    *p = Point3::new(p.x + by, p.y, p.z);
    let ones = vec![1.0; net.len()];
    spec.fit = geom::NurbsSurface::new(
        fit.knot_values_u().clone(),
        fit.knot_values_v().clone(),
        net,
        ones,
    )
    .unwrap();
    ApproxSurface::new(spec)
}

/// Whether the two walls are answered as apart off a strut, all of it shared.
fn apart(a: &ApproxSurface<f64>, b: &ApproxSurface<f64>) -> bool {
    let (a, b) = (wall_of(a).unwrap(), wall_of(b).unwrap());
    two(&a, &b, |_, _| true, band()) == Some(true)
}

fn one_to_one(a: &ApproxSurface<f64>) -> bool {
    itself(&wall_of(a).unwrap(), band()) == Some(true)
}

/// The distance in the section past which the walls about `r` from the axis are
/// answered, for a climb `climb`: the band's far end by the lean, and by what
/// `Stance::nearness` allows for the turn between the two points.
fn asked_at(r: f64, climb: f64) -> f64 {
    let lean = 1.05 * climb / core::f64::consts::TAU / r;
    band().escalate() * (1.0 + lean * lean).sqrt()
}

/// **Every pair of a thread's walls, and each against itself, is answered**, at
/// 1 turn and at 20, right-handed and left, about a coordinate axis and about
/// none. Red where the climb at which the last wall runs on into the first is
/// not found, a strut is not read, or what the numbers of a leaning frame round
/// to is taken for a stray.
#[test]
fn every_pair_of_a_threads_walls_is_answered() {
    let upright = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let (frame, leant) = leaning(&m6());
    for (what, about) in [
        ("upright", (upright, &m6()[..])),
        ("leaning", (frame, &leant[..])),
    ] {
        for (climb, turns) in [(P, 1.0), (P, 20.0), (-P, 1.0)] {
            let what = format!("{what}, {climb:e}, {turns} turns");
            let walls = swept_about(about, climb, turns, Joined::Round);
            for (i, a) in walls.iter().enumerate() {
                assert!(one_to_one(a), "{what}: wall {i}");
                for (j, b) in walls.iter().enumerate().skip(i + 1) {
                    assert!(apart(a, b), "{what}: {i} and {j}");
                    assert!(apart(b, a), "{what}: {j} and {i}");
                }
            }
        }
    }
}

/// A square wire `high` along the axis, five millimetres from it.
fn wire(high: f64) -> Vec<Piece> {
    let (a, b) = (4.5e-3, 5.5e-3);
    outline(&[(a, 0.0), (b, 0.0), (b, high), (a, high), (a, 0.0)])
}

/// **Two walls that the turns bring together are answered only past the band**:
/// a spring whose foot stands over the top of the turn below by `gap`. At a
/// negative gap, of a few ε or half the wire, some two of its walls cross; at
/// nothing the foot and the top touch; and in the band they are not told. Red where only the copy as it
/// stands is asked, as the foot and the top then are a wire apart, or where the
/// walls' own band is asked of the section.
#[test]
fn turns_that_overlap_or_stand_within_the_band_are_not_answered() {
    let eps = tol().eps();
    let most = asked_at(4.5e-3, P);
    for (gap, clear) in [
        (-0.5 * P, false),
        (-300.0 * eps, false),
        (-3.0 * eps, false),
        (0.0, false),
        (5.0 * eps, false),
        (0.999 * most, false),
        (most + 3.0 * eps, true),
        (0.5 * P, true),
    ] {
        // Down the axis the walls are asked the other way round.
        for climb in [P, -P] {
            let walls = swept(&wire(P - gap), climb, 3.0, Joined::Round);
            let every = (0..4).all(|i| {
                let on = |j: usize| if climb > 0.0 { (i, j) } else { (j, i) };
                (i + 1..4).map(on).all(|(i, j)| apart(&walls[i], &walls[j]))
            });
            assert_eq!(every, clear, "{gap:e}, {climb:e}");
            if gap.abs() < most {
                assert!(!apart(&walls[0], &walls[2]), "{gap:e}, {climb:e}");
            }
        }
    }
}

/// **The walls of a steep screw stand far nearer than their section's curves**:
/// on a climb of a metre at a millimetre from the axis, 160 times. A gap of
/// fifty bands in the section is then not told apart, and one of a thousand is.
/// Between two lines and between two arcs alike. Red where the lean is left out,
/// or an arc is taken to stand farther from the axis than it does.
#[test]
fn a_gap_in_the_section_of_a_steep_screw_is_not_the_walls() {
    let (climb, r) = (1.0, 1.0e-3);
    let flat = |z: f64| line((r, z), (2.0 * r, z));
    // Its circle comes as near the axis as the lines do.
    let bow = |z: f64| arc((1.5 * r, z), 0.5 * r, (1.0, 2.1));
    let one = band().escalate();
    let kinds: [(&str, &dyn Fn(f64) -> Piece); 2] = [("lines", &flat), ("arcs", &bow)];
    for (what, of) in kinds {
        let at = |gap: f64| {
            let walls = swept(&[of(0.0), of(gap)], climb, 0.05, Joined::None);
            apart(&walls[0], &walls[1])
        };
        // A gap along the axis is what the lean shortens.
        assert!(!at(50.0 * one), "{what}");
        if 1000.0 * one < 1.0e-3 {
            assert!(at(1000.0 * one), "{what}");
        }
    }
}

/// **Two walls whose sections stand climbs apart are asked at the copies that
/// bring them together**: a line, and an arc or a line five climbs up the axis,
/// which its fifth copy crosses or clears. Red where either kind's heights are
/// not read.
#[test]
fn sections_that_stand_climbs_apart_are_asked_where_their_copies_meet() {
    let (r, up) = (5.0e-3, 5.0 * P);
    let bow = arc((r, up), 0.3 * P, (0.4, 2.7));
    let slant = line((r - 0.2 * P, up), (r + 0.2 * P, up + 0.3 * P));
    for high in [bow, slant] {
        for (z, clear) in [(0.2 * P, false), (0.7 * P, true)] {
            let low = line((r - 0.5 * P, z), (r + 0.5 * P, z));
            for climb in [P, -P] {
                let walls = swept(&[low.clone(), high.clone()], climb, 1.0, Joined::None);
                for (a, b) in [(0, 1), (1, 0)] {
                    let told = apart(&walls[a], &walls[b]);
                    assert_eq!(told, clear, "{z:e}, {climb:e}, {a}: {:?}", high.0);
                }
            }
        }
    }
}

/// **A wall whose net was moved is charged by as much as it moved**: with one
/// pole moved by 300 ε, a gap that clears by less than that is not told, and its
/// own strut is not read; the wall as fitted is answered at both. Red where
/// the strays are left out, or read off what the wall states.
#[test]
fn a_moved_pole_is_charged_to_every_pair_of_its_wall() {
    let eps = tol().eps();
    let gap = asked_at(4.5e-3, P) + 100.0 * eps;
    let walls = swept(&wire(P - gap), P, 3.0, Joined::Round);
    let up = walls[0].fit().control_counts().1 / 2;
    let moved = with_a_pole_moved(&walls[0], (3, up), 300.0 * eps);
    assert!(apart(&walls[0], &walls[2]));
    assert!(!apart(&moved, &walls[2]) && !apart(&walls[2], &moved));
    // Beside the strut that it shares with the next wall, which the pole does
    // not touch, by as much as its own section runs there.
    let last = walls[0].fit().control_counts().0 - 1;
    let far = with_a_pole_moved(&walls[0], (last - 1, up), 0.2 * P);
    assert!(apart(&walls[0], &walls[1]));
    assert!(!apart(&far, &walls[1]) && !one_to_one(&far));
}

/// **A wall whose net was moved until it folds is not one-to-one, nor apart from
/// the wall beside it**, on a climb that keeps every other turn far off: one pole
/// of the row where the turn starts, or of the one where it ends, moved along the
/// row, runs a flat wall back over itself, and moved in, runs a slanted one across
/// the wall that it shares the strut with. Moved by a thousandth of its length it
/// is answered. Red where the strays are left out of what is read within one
/// wall, or beside a strut, of either: the net's section is read off the first
/// row, and shows nothing of the last.
#[test]
fn a_wall_that_folds_near_its_strut_is_not_answered() {
    let (joint, long) = ((4.0e-3, 0.0), 1.0e-3);
    let to = |turn: f64| (joint.0 + long * turn.cos(), long * turn.sin());
    let of = |way: f64, last: bool, by: f64| {
        let section = [reversed(&line(joint, to(1.05))), line(joint, to(way))];
        let walls = swept(&section, 200.0 * P, 1.0, Joined::Chain);
        let row = usize::from(last) * (walls[1].fit().control_counts().1 - 1);
        let moved = with_a_pole_moved(&walls[1], (1, row), by * long);
        (walls[0].clone(), moved)
    };
    for last in [false, true] {
        for by in [0.001, -0.001] {
            for way in [0.0, 0.5] {
                let (beside, near) = of(way, last, by);
                assert!(one_to_one(&near), "{way}, {last}, {by}");
                let both = apart(&beside, &near) && apart(&near, &beside);
                assert!(both, "{way}, {last}, {by}");
            }
        }
        assert!(!one_to_one(&of(0.0, last, -0.6).1), "{last}");
        let (beside, across) = of(0.5, last, -0.6);
        assert!(!apart(&beside, &across), "{last}");
        assert!(!apart(&across, &beside), "{last}");
    }
}

/// **A strut is one column in both nets, pole for pole**: with one pole of it an
/// ulp off in one net the two are not answered. Red where all but one are
/// compared, for the first, the last and one between.
#[test]
fn a_strut_equal_in_all_poles_but_one_is_not_read() {
    let walls = swept(&m6(), P, 2.0, Joined::Round);
    let (along, up) = walls[0].fit().control_counts();
    assert!(apart(&walls[0], &walls[1]));
    for j in [0, up / 2, up - 1] {
        let p = walls[0].fit().control()[(along - 1) * up + j];
        let by = p.x.abs().next_up() - p.x.abs();
        let off = with_a_pole_moved(&walls[0], (along - 1, j), by);
        assert!(!apart(&off, &walls[1]) && !apart(&walls[1], &off), "{j}");
    }
}

/// **Two curves that leave their joint and cross again are not answered**,
/// wherever along them that is: a line, and an arc that leaves it at `turn` and
/// comes back to it a chord on. A strut's reading holds a half, a quarter and so
/// on of each section and the curves are asked from three quarters of that, so
/// the chords end to either side of those places. Red where the curves are not
/// asked, where a strut's reading holds four times what it has shown (twice, it
/// still ends before a line and an arc can meet), or where one section alone is
/// asked to leave the line between them.
#[test]
fn a_crossing_anywhere_past_the_joint_is_not_answered() {
    let (r, long) = (4.0e-3, 1.0e-3_f64);
    let joint = (r, 0.0);
    let answered = |turn: f64, share: f64, past: f64| {
        let chord = long * share;
        let radius = 0.5 * chord / turn.sin();
        // The arc's centre is under the chord's middle, and it leaves the joint
        // `turn` over the line.
        let centre = (r + 0.5 * chord, -radius * turn.cos());
        let half = core::f64::consts::FRAC_PI_2;
        let round = arc(centre, radius, (half + turn, half - past));
        let section = [reversed(&round), line(joint, (r + long, 0.0))];
        let walls = swept(&section, 2.0 * P, 1.0, Joined::Chain);
        let told = apart(&walls[0], &walls[1]);
        assert_eq!(told, apart(&walls[1], &walls[0]), "{turn}, {share}, {past}");
        told
    };
    for turn in [0.3, 1.3] {
        for share in [0.1, 0.18, 0.24, 0.26, 0.37, 0.4, 0.49, 0.51, 0.76, 0.99] {
            assert!(!answered(turn, share, turn + 0.2), "{turn}, {share}");
        }
        // The same arc stopped short of the line is answered.
        assert!(answered(turn, 0.51, 0.5 * turn), "{turn}");
    }
}

fn reversed((curve, (a, b)): &Piece) -> Piece {
    (curve.clone(), (*b, *a))
}

/// **Two curves that leave their joint the same way are not answered**: a line
/// and an arc tangent to it, a cusp. The same arc run on past the joint, where
/// the line runs smoothly on from it, is. Red where the strut is taken to part a
/// cusp.
#[test]
fn a_cusp_is_not_answered() {
    let joint = (4.0e-3, 0.0);
    let straight = line(joint, (5.0e-3, 0.0));
    let half = core::f64::consts::FRAC_PI_2;
    for (way, answered) in [(-0.8, false), (0.8, true)] {
        let round = arc((joint.0, -1.0e-3), 1.0e-3, (half, half + way));
        let section = [reversed(&round), straight.clone()];
        let walls = swept(&section, 4.0 * P, 1.0, Joined::Chain);
        assert_eq!(apart(&walls[0], &walls[1]), answered, "{way}");
    }
}

/// **An arc of nearly a whole turn is one-to-one only where its ends stand past
/// the band**, and one that runs over itself never. Red where a chord is read
/// as growing past half a turn.
#[test]
fn an_arc_whose_ends_come_together_is_not_one_to_one() {
    let radius = 0.3e-3;
    let short = |gap: f64| {
        let turn = core::f64::consts::TAU - gap / radius;
        swept(
            &[arc((5.0e-3, 0.0), radius, (0.0, turn))],
            2.0 * P,
            1.0,
            Joined::None,
        )
    };
    let far = asked_at(5.0e-3 - radius, 2.0 * P);
    assert!(one_to_one(&short(2.0 * far)[0]));
    assert!(!one_to_one(&short(0.5 * far)[0]));
    assert!(!one_to_one(&short(-0.1 * radius)[0]));
}

/// **A wall that a turn brings onto itself is not one-to-one**: an arc taller
/// than the climb, which the next turn's copy of it crosses, and a line along
/// the axis longer than the climb, which the copy runs over. On a climb that
/// clears each, it is. Red where the copies are not asked.
#[test]
fn a_wall_that_meets_its_own_next_turn_is_not_one_to_one() {
    let radius = 0.6 * P;
    let bow = arc((5.0e-3, 0.0), radius, (-2.5, 2.5));
    let up = line((5.0e-3, 0.0), (5.0e-3, 1.2 * P));
    for section in [bow, up] {
        for (climb, answered) in [(P, false), (-P, false), (1.5 * P, true)] {
            let wall = &swept(core::slice::from_ref(&section), climb, 3.0, Joined::None)[0];
            assert_eq!(one_to_one(wall), answered, "{climb:e}: {:?}", section.0);
        }
    }
}

/// **A wall held in ranges is not answered**: its climb is one of two
/// neighbouring numbers, and what is equal to it is not known to be it. Red
/// where the numbers are compared by their ends.
#[test]
fn a_wall_held_in_ranges_is_not_answered() {
    let (curve, span) = &m6()[0];
    let boxed = |climb: Interval| {
        let lift = geom_core::lift::Stated(Interval::from_f64);
        let stated = SweptByScrew {
            screw: Screw {
                frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                climb,
            },
            curve: curve.fixture_at(lift),
            span: (point(span.0), point(span.1)),
            rise: point(P),
        };
        let fit = screw_fit::fit_section(&stated, tol()).unwrap();
        let spans = screw_fit::turn_spans(&stated.screw, stated.rise, fit.reach(), tol()).unwrap();
        ApproxSurface::new(screw_fit::wall(&stated, &fit, spans).unwrap())
    };
    assert!(wall_of(&boxed(point(P))).is_some());
    let range = Interval::from_bounds(P, P.next_up());
    assert!(wall_of(&boxed(range)).is_none());
}

/// **A strut that the two faces do not share all of is not read**, where a
/// column that both nets hold is told so. Red where that is not asked.
#[test]
fn a_strut_that_the_faces_do_not_share_is_not_read() {
    let walls = swept(&m6(), P, 1.0, Joined::Round);
    let (a, b) = (wall_of(&walls[0]).unwrap(), wall_of(&walls[1]).unwrap());
    assert_eq!(two(&a, &b, |_, _| true, band()), Some(true));
    assert_eq!(two(&a, &b, |_, _| false, band()), None);
}

/// An edge of a wall's face that is a line of its chart: `held` at `at`, its
/// ends at the `u` given.
fn edge(
    key: crate::EdgeKey,
    ends: [crate::VertexKey; 2],
    (held, at): (Axis, f64),
    u: [f64; 2],
) -> crate::injective::Rim {
    let image = u.map(|u| geom_core::Point2::new(point(u), point(0.5)));
    crate::injective::Rim {
        key,
        arc: None,
        stated: None,
        ends,
        pair_chart: Default::default(),
        uses: vec![crate::injective::Use {
            plus: true,
            image: Some(image),
            iso: Some(crate::injective::Iso {
                held,
                at: point(at),
                full: false,
            }),
            curve: None,
        }],
        plane_image: Default::default(),
    }
}

/// **What a face holds of a column is the other's only where each edge there
/// is, or touches it at a vertex of the other's**: an edge along the column of
/// this face alone, and a rim that ends on it at a vertex that the other lacks,
/// each say no. Red where either is let through.
#[test]
fn an_edge_on_the_column_is_to_be_the_others_too() {
    let mut edges = slotmap::SlotMap::<crate::EdgeKey, ()>::with_key();
    let mut vertices = slotmap::SlotMap::<crate::VertexKey, ()>::with_key();
    let [strut, rim, cut] = [(); 3].map(|()| edges.insert(()));
    let [foot, far, top] = [(); 3].map(|()| vertices.insert(()));
    let other = |vs: &[crate::VertexKey]| Boundary {
        edges: vec![edge(strut, [foot, top], (Axis::U, 0.0), [0.0; 2])],
        vertices: vs.iter().map(|&v| (v, Point3::origin())).collect(),
        ..Boundary::default()
    };
    let theirs = other(&[foot, top]);
    let both_hold = |own: crate::injective::Rim, theirs: &Boundary| {
        let mine = Boundary {
            edges: vec![edge(strut, [foot, top], (Axis::U, 0.0), [0.0; 2]), own],
            ..Boundary::default()
        };
        strut_is_shared(&mine, SectionEnd::Start, theirs)
    };
    let row = || edge(rim, [foot, far], (Axis::V, 0.0), [0.0, 1.0]);
    assert!(both_hold(row(), &theirs));
    assert!(!both_hold(row(), &other(&[top])));
    let column = |at| edge(cut, [far, far], (Axis::U, at), [at; 2]);
    assert!(both_hold(column(0.5), &theirs));
    assert!(!both_hold(column(0.0), &theirs));
    // An edge whose image is no line of the chart is not read.
    let mut bent = column(0.5);
    bent.uses[0].iso = None;
    assert!(!both_hold(bent, &theirs));
}
