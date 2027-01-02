//! **A loft's corner edge touching a plane at one point inside itself, in
//! every operation and order, and at rest.** The loft runs through three
//! squares set corner-on, of half diagonal 1, 1.4 and 1 at z = 0, 1 and 2.
//! Its corner edge toward `x` is a spline, `x = 1 + 0.4 z(2 − z)`, and
//! touches the plane x = 1.4 at z = 1, where both walls beside it leave the
//! plane at 45°.
//!
//! The Boolean splits the edge at the touch as it splits a circle there
//! (`geom-brep`'s `curve_face::composite`, a touch), and the sectors about
//! the point say what is material: outside the loft, a brick touches it from
//! outside; round a hole of the loft's shape, the material holds the plane
//! about the point and the brick is inside it. The record is the same.
//!
//! At rest the walls are read against the brick's near face by their edge's
//! touch on record (`census/stands_on.rs`), and against its other faces by
//! where the wall comes near the plane (`geom-brep`'s `wall_near`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Tol};
use sweep::test_support::{brick, finished, stacked_at};
use topo::{
    AtRestBody, BooleanError, BooleanResult, BooleanResultKind, Cell, ContactRecords,
    ValidationError,
};

fn tol() -> Tol {
    Tol::witness()
}

/// The loft through squares set corner-on, a unit apart up z.
fn loft(half_diagonals: &[f64]) -> AtRestBody<f64> {
    let square = |r: f64| {
        let corners = [(r, 0.0), (0.0, r), (-r, 0.0), (0.0, -r)];
        let corners = corners.map(|(x, y)| (Point2::new(x, y), 0.0));
        vec![profile::test_support::bulge_loop(corners.to_vec())]
    };
    through(half_diagonals.iter().copied().map(square).collect())
}

/// The loft through the sections, a unit apart up z.
fn through(sections: Vec<sweep::Section>) -> AtRestBody<f64> {
    let up: Vec<f64> = (0..sections.len()).map(|k| k as f64).collect();
    let loft = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&up),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    );
    finished("the loft", loft.expect("the loft").body.into_body(), tol())
}

fn bulged() -> AtRestBody<f64> {
    loft(&[1.0, 1.4, 1.0])
}

/// `2 ∫ (1 + 0.4 s)² dz` over the loft, `s = z(2 − z)`.
const BULGED: f64 = 2.0 * (2.0 + 0.8 * 4.0 / 3.0 + 0.16 * 16.0 / 15.0);

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    finished("a brick", brick::<f64>(x, y, z, tol()), tol())
}

/// The brick whose near face the edge touches from outside, of volume 2.
fn stand() -> AtRestBody<f64> {
    block((1.4, 2.4), (-1.0, 1.0), (0.5, 1.5))
}

type Run = Result<BooleanResult<f64>, BooleanError>;

fn built(what: &str, run: Run) -> topo::BooleanBody<f64> {
    match run {
        Ok(BooleanResult::Body(body)) => body,
        other => panic!("{what}: wanted a body, got {:?}", other.map(|_| "empty")),
    }
}

/// `body` measures `want`, to the reading's own pad and a part in `10¹²`.
fn measures(what: &str, body: &AtRestBody<f64>, want: f64) {
    let read = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap_or_else(|e| panic!("{what}: does not measure: {e:?}"))
        .enclosure;
    assert!(
        (read.volume - want).abs() <= read.volume_pad + 1e-12 * want.max(1.0),
        "{what}: volume {} ± {:e}, wanted {want}",
        read.volume,
        read.volume_pad
    );
}

/// The result, of the kind, the volume and the number of edge–face records
/// asked, with nothing else on record.
fn stated(
    what: &str,
    run: Run,
    kind: BooleanResultKind,
    volume: f64,
    records: usize,
) -> topo::BooleanBody<f64> {
    let got = built(what, run);
    assert_eq!(got.kind, kind, "{what}");
    let cells: Vec<[Cell; 2]> = (got.contacts().rows().iter())
        .map(|c| c.record.cells())
        .collect();
    assert!(
        cells.len() == records
            && (cells.iter()).all(|c| matches!(c, [Cell::Edge(_), Cell::Face(_)])),
        "{what}: {cells:?}"
    );
    measures(what, &got.body, volume);
    got
}

/// What the at-rest census leaves of a result on its own records.
fn at_rest(got: &topo::BooleanBody<f64>) -> Result<(), Vec<ValidationError>> {
    got.body.validate_pseudomanifold(got.contacts(), tol())
}

/// [`stated`], and the at-rest census reads it clear.
fn is(what: &str, run: Run, kind: BooleanResultKind, volume: f64, records: usize) {
    let got = stated(what, run, kind, volume, records);
    assert_eq!(at_rest(&got), Ok(()), "{what}: at rest");
}

fn nothing(what: &str, run: Run) {
    assert!(matches!(run, Ok(BooleanResult::Empty)), "{what}: not empty");
}

#[test]
fn a_brick_touches_a_corner_edge_from_outside() {
    use BooleanResultKind::{Assembly, OperandA};
    let (x, y) = (bulged(), stand());
    for (what, a, b, va) in [("loft first", &x, &y, BULGED), ("brick first", &y, &x, 2.0)] {
        is(what, topo::union(a, b, tol()), Assembly, BULGED + 2.0, 1);
        is(what, topo::subtract(a, b, tol()), OperandA, va, 0);
        nothing(what, topo::intersect(a, b, tol()));
    }
}

/// **The same edge of a hole**: the brick stands in the block's material,
/// which holds the plane about the point, so the brick is part of it. Cut
/// away, it leaves a void that touches the hole's edge.
#[test]
fn a_brick_inside_a_block_touches_a_holes_corner_edge() {
    use BooleanResultKind::{OperandA, OperandB, Voided};
    let slab = block((-3.0, 3.0), (-3.0, 3.0), (0.25, 1.75));
    let host = built("the host", topo::subtract(&slab, &bulged(), tol())).body;
    // The loft between z = 0.25 and 1.75, with s in integrals as above.
    let volume = 48.719_625;
    measures("the host", &host, volume);
    let small = block((1.4, 2.4), (-0.5, 0.5), (0.5, 1.5));
    is(
        "host ∪",
        topo::union(&host, &small, tol()),
        OperandA,
        volume,
        0,
    );
    is(
        "host ∖",
        topo::subtract(&host, &small, tol()),
        Voided,
        volume - 1.0,
        1,
    );
    is(
        "host ∩",
        topo::intersect(&host, &small, tol()),
        OperandB,
        1.0,
        0,
    );
    is(
        "∪ host",
        topo::union(&small, &host, tol()),
        OperandB,
        volume,
        0,
    );
    is(
        "∩ host",
        topo::intersect(&small, &host, tol()),
        OperandA,
        1.0,
        0,
    );
    nothing("∖ host", topo::subtract(&small, &host, tol()));
}

/// **At a waist the edge goes into the brick either side of the touch**, and
/// the walls' two sections meet at the point, which no germ is built for.
#[test]
fn a_waists_corner_edge_refuses_by_name() {
    let (x, y) = (
        loft(&[1.4, 1.0, 1.4]),
        block((1.0, 2.4), (-1.0, 1.0), (0.5, 1.5)),
    );
    for (what, a, b) in [("loft first", &x, &y), ("brick first", &y, &x)] {
        for run in [
            topo::union(a, b, tol()),
            topo::subtract(a, b, tol()),
            topo::intersect(a, b, tol()),
        ] {
            assert!(
                matches!(run, Err(BooleanError::GermSectionUnbuilt { .. })),
                "{what}: {:?}",
                run.map(|_| "built")
            );
        }
    }
}

/// **An edge between two walls that are tangent to the plane there refuses.**
/// The loft through circles runs smooth across its seams, and the brick's near
/// face touches it at one. The edge's touch is read, and no wall beside it
/// leaves the plane at an angle, which is what the sectors about it are read by.
#[test]
fn a_smooth_seam_touching_a_plane_refuses_by_name() {
    let circle = |r: f64| {
        vec![profile::test_support::bulge_loop(vec![
            (Point2::new(r, 0.0), 1.0),
            (Point2::new(-r, 0.0), 1.0),
        ])]
    };
    let (x, y) = (through([1.0, 1.4, 1.0].map(circle).to_vec()), stand());
    for (what, a, b) in [("loft first", &x, &y), ("brick first", &y, &x)] {
        for run in [
            topo::union(a, b, tol()),
            topo::subtract(a, b, tol()),
            topo::intersect(a, b, tol()),
        ] {
            let Err(BooleanError::Escalated(why)) = run else {
                panic!("{what}: {:?}", run.map(|_| "built"));
            };
            assert!(
                format!("{why:?}").contains("decision: BisectorSide"),
                "{what}: {why:?}"
            );
        }
    }
}

/// What the census leaves undecided of the union of the bulged loft and
/// `stand`, which holds the touch on record.
fn undecided(what: &str, stand: &AtRestBody<f64>) -> usize {
    let united = built(what, topo::union(&bulged(), stand, tol()));
    assert_eq!(united.body.solids().count(), 2, "{what}");
    assert_eq!(united.contacts().rows().len(), 1, "{what}");
    let errors = (united.body)
        .validate_pseudomanifold(united.contacts(), tol())
        .err()
        .unwrap_or_default();
    assert!(
        (errors.iter()).all(|e| matches!(e, ValidationError::CensusUndecidable { .. })),
        "{what}: {errors:?}"
    );
    errors.len()
}

/// **What stands behind the plane beside the touch is clear of the walls
/// where it is off their near part.** The near part runs along the edge, to
/// under `3.5 √(Kε)` from the point. A pocket that starts past it is clear,
/// and one it reaches is not; so is a boss, wherever it stands.
#[test]
fn a_pocket_beside_the_touch_is_clear_and_one_at_it_or_a_boss_is_not() {
    let root = Band::linear(tol()).unwrap().escalate().sqrt();
    for (from, clear) in [(2.5 * root, false), (4.0 * root, true), (0.05, true)] {
        let pocket = block((1.3, 1.6), (-0.3, 0.3), (1.0 + from, 1.3));
        let cut = built("the pocket", topo::subtract(&stand(), &pocket, tol()));
        let left = undecided("the pocketed brick", &cut.body);
        assert_eq!(left == 0, clear, "a pocket from {from}: {left}");
    }
    // The edge is 1 mm off the plane where the boss, 0.4 mm high, starts.
    let boss = block((1.4 - 4e-4, 1.6), (-0.3, 0.3), (1.05, 1.3));
    let bossed = built("the boss", topo::union(&stand(), &boss, tol()));
    assert!(undecided("the bossed brick", &bossed.body) > 0);
}

/// The corner edge toward x of the loft through five squares, and how far it
/// reaches at each of its two bulges, up z.
fn bulges(twice: &AtRestBody<f64>) -> (topo::EdgeKey, [f64; 2]) {
    (twice.edges())
        .filter_map(|(k, _)| Some((k, twice.edge(k)?.certified()?)))
        .filter(|(_, c)| matches!(c.carrier(), geom::Curve3::Nurbs(_)))
        .map(|(k, c)| {
            let (a, b) = c.params();
            let at = |t: f64| c.carrier().eval(t);
            let middle = 0.5 * (a + b);
            let mut greatest = [(a, middle), (middle, b)].map(|(mut lo, mut hi)| {
                for _ in 0..200 {
                    let (l, h) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                    if at(l).x < at(h).x { lo = l } else { hi = h }
                }
                at(0.5 * (lo + hi))
            });
            greatest.sort_by(|p, q| p.z.total_cmp(&q.z));
            (k, greatest.map(|p| p.x))
        })
        .max_by(|p, q| p.1[0].total_cmp(&q.1[0]))
        .expect("a spline edge")
}

/// `slab`'s face on the plane x = `at`.
fn near_face(slab: &AtRestBody<f64>, at: f64) -> topo::FaceKey {
    (slab.faces().map(|(k, _)| k))
        .find(|&k| {
            matches!(slab.face_surface(k), Ok(geom::Surface::Plane { frame })
                if frame.axis().x.abs() > 0.9 && (frame.origin().x - at).abs() < 1e-3)
        })
        .expect("the near face")
}

/// **An edge with two touches: each has to be on record.** The loft through
/// five squares has two equal bulges. On one face the two are one record,
/// which names cells and no point, and the faces read clear. With the face
/// parted between them by a groove each touch has its own record, and the two
/// near faces read clear on both; with either off the record, neither does.
/// The groove's own faces stand between the touches, in the one ball that
/// holds both near parts, and stay undecided.
#[test]
fn a_second_touch_is_not_covered_by_the_first() {
    let twice = loft(&[1.1, 1.4, 1.1, 1.4, 1.1]);
    let (_, [low, high]) = bulges(&twice);
    let reach = low.max(high);
    let whole = block((reach, reach + 1.0), (-2.0, 2.0), (0.5, 3.5));
    let united = built("one face", topo::union(&twice, &whole, tol()));
    assert_eq!(united.contacts().rows().len(), 1, "one face");
    assert_eq!(
        united
            .body
            .validate_pseudomanifold(united.contacts(), tol()),
        Ok(()),
        "one face"
    );

    let groove = block((reach - 0.1, reach + 0.3), (-3.0, 3.0), (1.9, 2.1));
    let parted = built("the groove", topo::subtract(&whole, &groove, tol())).body;
    let united = built("two faces", topo::union(&twice, &parted, tol()));
    let rows = united.contacts().rows();
    assert_eq!(rows.len(), 2, "two faces");
    let near = [0, 1].map(|k| {
        let [_, Cell::Face(face)] = rows[k].record.cells() else {
            panic!("an edge and a face");
        };
        topo::EntityId::Face(face)
    });
    assert_ne!(near[0], near[1]);
    for kept in [rows, &rows[..1], &rows[1..]] {
        let mut records = ContactRecords::default();
        records.extend(kept.iter().cloned());
        let errors = (united.body)
            .validate_pseudomanifold(&records, tol())
            .expect_err("the groove's faces are undecided");
        let named = near.map(|face| {
            errors.iter().any(|e| {
                matches!(e, ValidationError::CensusUndecidable { a, b, .. }
                    if *a == face || *b == face)
            })
        });
        assert_eq!(named, [kept.len() < 2; 2], "{kept:?}: {errors:?}");
    }
}

/// **An edge whose reading leaves a window is not held by its record.** The
/// second bulge stands lower than the first, which touches the plane on
/// record: well clear of the band, the wall is held, and in the band's gap,
/// where the edge may touch again, it is not. With the edge off the record
/// neither is.
#[test]
fn a_recorded_touch_does_not_hold_an_edge_that_is_left_a_window() {
    for (lower, held) in [(3.0, false), (1e3, true)] {
        let low = 1.4 - lower * tol().eps();
        let twice = loft(&[1.1, 1.4, 1.1, low, 1.1]);
        let (edge, [low, high]) = bulges(&twice);
        let reach = low.max(high);
        let plate = block((reach, reach + 1.0), (-2.0, 2.0), (0.5, 3.5));
        let near = near_face(&plate, reach);
        let (a, b) = topo::readback::edge_sides(&twice, edge).unwrap().faces();
        for wall in [a, b] {
            let stands = |edges: &[topo::EdgeKey]| {
                let record: (&[topo::VertexKey], &[topo::EdgeKey], _) = (&[], &[], edges);
                topo::test_support::stands_as_recorded(
                    (&twice, wall),
                    (&plate, near),
                    record,
                    tol(),
                )
            };
            assert_eq!(stands(&[edge]), held, "the second bulge {lower} ε lower");
            assert!(!stands(&[]), "off the record, {lower} ε lower");
        }
    }
}

/// **A recorded touch excuses no crossing beside it.** The record names an
/// edge and a face, and no point of them. The loft's first bulge touches the
/// slab's near face, as the record says; its second is 1 cm further out, and
/// goes in through the same face. The census names the two, and holds neither
/// wall by the record.
#[test]
fn a_recorded_touch_excuses_no_crossing_of_the_same_edge_and_face() {
    let (even, uneven) = (
        loft(&[1.1, 1.4, 1.1, 1.4, 1.1]),
        loft(&[1.1, 1.4, 1.1, 1.41, 1.1]),
    );
    for (twice, clear) in [(&even, true), (&uneven, false)] {
        let (edge, bulges) = bulges(twice);
        let at = bulges[0];
        let slab = block((at, at + 1.0), (-2.0, 2.0), (0.5, 3.5));
        let near = near_face(&slab, at);
        let mut both: topo::Body<f64> = (**twice).clone();
        let keys = topo::graft_disjoint_all_keyed(&mut both, &slab).unwrap();
        let near = keys.face(near).unwrap();
        let mut records = ContactRecords::default();
        let record = topo::Contact::new(&both, Cell::Edge(edge), Cell::Face(near));
        records.extend([topo::Cited::new(record.unwrap(), topo::Cites::decided(0))]);
        let left = topo::validate_pseudomanifold(&both, &records, tol());
        let left = left.err().unwrap_or_default();
        let (a, b) = topo::readback::edge_sides(&both, edge).unwrap().faces();
        let held = [a, b].map(|wall| {
            topo::test_support::stands_as_recorded(
                (&both, wall),
                (&both, near),
                (&[], &[], &[edge]),
                tol(),
            )
        });
        assert_eq!(held, [clear; 2], "{bulges:?}");
        let named = [a, b].map(|wall| {
            let pair = [topo::EntityId::Face(wall), topo::EntityId::Face(near)];
            left.iter().any(|e| {
                matches!(e, ValidationError::CensusUndecidable { a, b, .. }
                    if pair.contains(a) && pair.contains(b))
            })
        });
        assert_eq!(named, [!clear; 2], "{bulges:?}: {left:?}");
        assert_eq!(left.is_empty(), clear, "{bulges:?}: {left:?}");
    }
}

/// **By how far the brick stands clear of the edge, or goes in.** Within the
/// band's zero it touches. In the band's gap it refuses on the margin. Clear
/// of the band the two are apart, with no record. The census then leaves the
/// two undecided, where it reads the touch clear
/// (`work/sectarms/a-wall-a-hair-clear-of-a-plane-is-undecided-at-rest.md`).
#[test]
fn a_brick_near_the_edge_touches_refuses_in_the_band_or_is_apart() {
    use BooleanResultKind::{Assembly, OperandA};
    let (x, eps) = (bulged(), tol().eps());
    for by in [0.3, -0.3, 3.0, -3.0, 30.0, 300.0, 1e4] {
        let deep = 1.0 - by * eps;
        let y = block((2.4 - deep, 2.4), (-1.0, 1.0), (0.5, 1.5));
        for (a, b, va) in [(&x, &y, BULGED), (&y, &x, 2.0 * deep)] {
            let what = format!("{by} ε");
            let (or, less, and) = (
                topo::union(a, b, tol()),
                topo::subtract(a, b, tol()),
                topo::intersect(a, b, tol()),
            );
            if f64::abs(by) == 3.0 {
                for run in [or, less, and] {
                    assert!(
                        matches!(run, Err(BooleanError::Escalated(_))),
                        "{what}: {:?}",
                        run.map(|_| "built")
                    );
                }
                continue;
            }
            let touches = usize::from(f64::abs(by) < 1.0);
            let united = stated(&what, or, Assembly, BULGED + 2.0 * deep, touches);
            assert_eq!(at_rest(&united).is_ok(), touches == 1, "{what}: at rest");
            is(&what, less, OperandA, va, 0);
            nothing(&what, and);
        }
    }
}

/// **Well in, the two overlap**, by `∫ (d − 0.4 s²)² ds` over the stretch of
/// the edge that is `d` deep: `16/15 · d² √(d / 0.4)`.
#[test]
fn a_brick_well_into_the_edge_cuts_it() {
    let x = bulged();
    let (d, seamed) = (1e-3, BooleanResultKind::Seamed);
    let shared = 16.0 / 15.0 * d * d * (d / 0.4f64).sqrt();
    let y = block((1.4 - d, 2.4), (-1.0, 1.0), (0.5, 1.5));
    let vy = 2.0 * (1.0 + d);
    for (a, b, va) in [(&x, &y, BULGED), (&y, &x, vy)] {
        for (what, run, want) in [
            ("∪", topo::union(a, b, tol()), BULGED + vy - shared),
            ("∖", topo::subtract(a, b, tol()), va - shared),
            ("∩", topo::intersect(a, b, tol()), shared),
        ] {
            let got = built(what, run);
            assert_eq!(got.kind, seamed, "{what}");
            measures(what, &got.body, want);
        }
    }
}

/// The loft whose corner edge touches the plane of its lower bulge, at
/// `z = 1`, and goes 1 cm through it at the upper one, with that plane's `x`.
fn touches_then_crosses() -> (AtRestBody<f64>, f64) {
    let uneven = loft(&[1.1, 1.4, 1.1, 1.41, 1.1]);
    let (_, [lower, _]) = bulges(&uneven);
    (uneven, lower)
}

/// The volume of `twice` past the plane `x = at` between the two heights: its
/// corner is square, so a section is a triangle of area `(x − at)²`.
fn past(twice: &AtRestBody<f64>, at: f64, (lo, hi): (f64, f64)) -> f64 {
    let (edge, _) = bulges(twice);
    let c = twice.edge(edge).unwrap().certified().unwrap();
    let (a, b) = c.params();
    let n = 100_000;
    let point = |k: i32| c.carrier().eval(a + (b - a) * f64::from(k) / f64::from(n));
    let mut volume = 0.0;
    let mut last = point(0);
    for k in 1..=n {
        let next = point(k);
        let (x, z) = (0.5 * (last.x + next.x), 0.5 * (last.z + next.z));
        if x > at && lo < z && z < hi {
            volume += (x - at).powi(2) * (next.z - last.z).abs();
        }
        last = next;
    }
    volume
}

/// Either side of the lower bulge within the band's zero, by a part of it.
/// Exactly at the bulge the operation refuses
/// ([`a_plane_exactly_at_the_touch_refuses_beside_a_crossing`]).
const BESIDE: [f64; 2] = [-0.3, 0.3];

/// The band's zero.
fn zero() -> f64 {
    Band::linear(tol()).unwrap().zero()
}

/// What `body` measures, and by how much it may be off.
fn measured(what: &str, body: &AtRestBody<f64>) -> [f64; 2] {
    let read = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()));
    let read = read.unwrap_or_else(|e| panic!("{what}: does not measure: {e:?}"));
    [read.enclosure.volume, read.enclosure.volume_pad]
}

/// The six runs of `x` and `y`, whose common part has the volume `common`,
/// each to its volume and clear at rest.
fn all_six(what: &str, x: &AtRestBody<f64>, y: &AtRestBody<f64>, common: f64) {
    let (vx, vy) = (measured(what, x), measured(what, y));
    let near = |op: &str, run: Run, want: f64| {
        let got = built(op, run);
        let [volume, pad] = measured(op, &got.body);
        // The intersection, whose own pad is slight, is held to the common part
        // alone; the other two to it beside the pads of two bodies.
        let whole = if op.contains('∩') {
            0.0
        } else {
            vx[1] + vy[1]
        };
        let off = pad + whole + 1e-8;
        assert!(
            (volume - want).abs() <= off,
            "{op}: {volume}, not {want} ± {off:e}"
        );
        assert_eq!(at_rest(&got), Ok(()), "{op}: at rest");
    };
    for (order, a, b, va) in [("one way", x, y, vx[0]), ("the other", y, x, vy[0])] {
        let run = |op: &str| format!("{what}, {op} {order}");
        near(&run("∪"), topo::union(a, b, tol()), vx[0] + vy[0] - common);
        near(&run("∖"), topo::subtract(a, b, tol()), va - common);
        near(&run("∩"), topo::intersect(a, b, tol()), common);
    }
}

/// **An edge that touches a face and further on crosses it is cut where it
/// crosses.** The edge is split at the touch, and its upper half, which starts
/// at the touch, is read against the same face again.
///
/// Red where a touch ends the reading of the span it is met on.
#[test]
fn an_edge_that_touches_a_face_and_then_crosses_it_is_cut() {
    let (uneven, bulge) = touches_then_crosses();
    for beside in BESIDE {
        let at = bulge + beside * zero();
        let slab = block((at, at + 1.0), (-2.0, 2.0), (0.5, 3.5));
        let what = format!("the loft, {beside} ε");
        all_six(&what, &uneven, &slab, past(&uneven, at, (0.5, 3.5)));
    }
}

/// The same edge as a hole's, the brick in the block about it.
#[test]
fn a_holes_edge_that_touches_a_face_and_then_crosses_it_is_cut() {
    let (uneven, bulge) = touches_then_crosses();
    let slab = block((-3.0, 3.0), (-3.0, 3.0), (0.25, 3.75));
    let host = built("the host", topo::subtract(&slab, &uneven, tol())).body;
    let at = bulge - 0.3 * zero();
    let small = block((at, at + 1.0), (-0.5, 0.5), (0.5, 3.5));
    let common = 3.0 - past(&uneven, at, (0.5, 3.5));
    all_six("the hole", &host, &small, common);
}

/// The same edge of a loft cut just above the touch, so that it starts there.
/// Cut at the touch or below it, the union's corner is not read clear at rest
/// (`work/sectarms/an-edge-that-dips-within-the-band-as-it-leaves-a-corner-on-a-face-is-called-a-crossing.md`).
#[test]
fn an_edge_that_starts_at_its_touch_and_then_crosses_is_cut() {
    let (uneven, bulge) = touches_then_crosses();
    let foot = peak(&uneven) + 1e-7;
    let above = block((-3.0, 3.0), (-3.0, 3.0), (foot, 3.9));
    let upper = built("the upper part", topo::intersect(&uneven, &above, tol())).body;
    let at = bulge + 0.3 * zero();
    let slab = block((at, at + 1.0), (-2.0, 2.0), (0.5, 3.5));
    let common = past(&uneven, at, (foot, 3.5));
    all_six("the upper part", &upper, &slab, common);
}

/// Where up z the lower bulge of `twice` is.
fn peak(twice: &AtRestBody<f64>) -> f64 {
    let (edge, _) = bulges(twice);
    let c = twice.edge(edge).unwrap().certified().unwrap();
    let (a, b) = c.params();
    let middle = 0.5 * (a + b);
    let at = |t: f64| c.carrier().eval(t);
    let (mut lo, mut hi) = if at(a).z < 2.0 {
        (a, middle)
    } else {
        (middle, b)
    };
    for _ in 0..200 {
        let (l, h) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if at(l).x < at(h).x { lo = l } else { hi = h }
    }
    at(0.5 * (lo + hi)).z
}

/// **With the plane exactly at the bulge, the wall's section with it holds
/// that one point beside the crossing's curve**, and its search refuses
/// (`work/sectarms/a-plane-exactly-at-a-corner-edges-touch-refuses-where-the-edge-crosses-it-too.md`).
#[test]
fn a_plane_exactly_at_the_touch_refuses_beside_a_crossing() {
    let (uneven, at) = touches_then_crosses();
    let slab = block((at, at + 1.0), (-2.0, 2.0), (0.5, 3.5));
    for (a, b) in [(&uneven, &slab), (&slab, &uneven)] {
        for run in [
            topo::union(a, b, tol()),
            topo::subtract(a, b, tol()),
            topo::intersect(a, b, tol()),
        ] {
            assert!(
                matches!(run, Err(BooleanError::GermSectionUnbuilt { .. })),
                "{:?}",
                run.map(|_| "built")
            );
        }
    }
}

/// **A touch reads clear at rest however the two are turned**: the brick's
/// faces that run up to the touched plane stand off the wall's near part along
/// their own normals, whichever way those point.
///
/// Red where they are parted from it by their covers' nearest alone.
#[test]
fn a_touch_reads_clear_at_rest_however_it_is_turned() {
    use geom_core::{RigidMotion, UnitVec3, Vec3};
    let skew = UnitVec3::along(Vec3::new(0.3, -0.5, 0.8));
    for (what, axis, angle, shift) in [
        ("about x", UnitVec3::exact_x(), 0.7, Vec3::zero()),
        ("about z", UnitVec3::exact_z(), 0.7, Vec3::zero()),
        ("askew", skew, 0.7, Vec3::new(57.0, -33.0, 21.0)),
        ("askew, further", skew, 2.0, Vec3::zero()),
    ] {
        let motion = RigidMotion::rotation_then_translation(axis, angle, shift).unwrap();
        let motion = topo::Isometry::Proper(motion);
        let x = bulged().moved_by(&motion, tol()).unwrap();
        let y = stand().moved_by(&motion, tol()).unwrap();
        let kind = BooleanResultKind::Assembly;
        is(what, topo::union(&x, &y, tol()), kind, BULGED + 2.0, 1);
    }
}

/// How far the corner edge toward x reaches at its bulge between two heights.
fn reach_between(x: &AtRestBody<f64>, (low, high): (f64, f64)) -> f64 {
    let (edge, _) = bulges(x);
    let c = x.edge(edge).unwrap().certified().unwrap();
    let (a, b) = c.params();
    let at = |t: f64| c.carrier().eval(t);
    let step = (b - a) / 1000.0;
    let best = (0..=1000)
        .map(|k| a + step * f64::from(k))
        .filter(|&t| low < at(t).z && at(t).z < high)
        .max_by(|&s, &t| at(s).x.total_cmp(&at(t).x))
        .unwrap();
    let (mut lo, mut hi) = (best - step, best + step);
    for _ in 0..200 {
        let (l, h) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if at(l).x < at(h).x { lo = l } else { hi = h }
    }
    at(0.5 * (lo + hi)).x
}

/// **Where along the edge the touch stands does not matter, nor how far the
/// crossing goes in**: crossed below the touch, and crossed 10 cm deep.
#[test]
fn an_edge_that_crosses_a_face_before_or_deep_beside_its_touch_is_cut() {
    for (what, upper, lower, touch) in [
        ("crossed first", 1.4, 1.41, (2.0, 4.0)),
        ("crossed deep", 1.5, 1.4, (0.0, 2.0)),
    ] {
        let x = loft(&[1.1, lower, 1.1, upper, 1.1]);
        let at = reach_between(&x, touch) + 0.3 * zero();
        let slab = block((at, at + 1.0), (-2.0, 2.0), (0.5, 3.5));
        all_six(what, &x, &slab, past(&x, at, (0.5, 3.5)));
    }
}

/// **An edge that touches a face, crosses it and touches it again**: no touch
/// ends the reading, whichever end it is read from, nor does the crossing.
#[test]
fn an_edge_that_touches_a_face_twice_about_a_crossing_is_cut() {
    let x = loft(&[1.1, 1.4, 1.1, 1.45, 1.1, 1.4, 1.1]);
    let [low, high] = [(0.0, 2.0), (4.0, 6.0)].map(|z| reach_between(&x, z));
    assert!(
        (low - high).abs() < 0.1 * zero(),
        "one plane: {low}, {high}"
    );
    let at = low + 0.3 * zero();
    let slab = block((at, at + 1.0), (-2.0, 2.0), (0.5, 5.5));
    all_six("two touches", &x, &slab, past(&x, at, (0.5, 5.5)));
}
