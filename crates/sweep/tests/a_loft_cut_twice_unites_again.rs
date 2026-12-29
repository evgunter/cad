//! **A loft cut at two heights unites again from its three pieces**, as one
//! n-ary union, in every order. The two end pieces lie on one wall a side and
//! share no point, and a wall merged from both borders the caps of each. And
//! the two ends alone, a few tolerances apart; and the two ends joined by
//! something else than the middle.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use sweep::test_support::{brick, finished, stacked_at};
use topo::{
    AtRestBody, BooleanError, BooleanErrorKind, BooleanResult, NaryEnd, NaryMember, NaryOp,
    NaryRefusal, SweepStrategy,
};

fn tol() -> Tol {
    Tol::witness()
}

/// A loft of the square of half-side one, scaled by `widths` and turned by
/// `turn` a section, at the heights 0, 1 and 2.
#[derive(Clone, Copy)]
struct Shape {
    widths: [f64; 3],
    turn: f64,
    /// How far along x the first section is moved, and the second four times.
    lean: f64,
}

const BARREL: Shape = Shape {
    widths: [1.0, 1.2, 1.0],
    turn: 0.0,
    lean: 0.0,
};
const TWIST: Shape = Shape {
    widths: [1.0; 3],
    turn: 0.2,
    lean: 0.0,
};
const FLAT: Shape = Shape {
    widths: [1.0; 3],
    turn: 0.0,
    lean: 0.0,
};
const LEANING: Shape = Shape {
    lean: 0.125,
    ..FLAT
};

impl Shape {
    /// Where each section takes the square's unit, as a complex number.
    fn section(self, i: usize) -> (f64, f64) {
        let (s, c) = (self.turn * i as f64).sin_cos();
        (self.widths[i] * c, self.widths[i] * s)
    }

    fn loft(self) -> AtRestBody<f64> {
        let sections = [0, 1, 2].map(|i| {
            let (c, s) = self.section(i);
            let along = self.lean * (i * i) as f64;
            let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .map(|(x, y): (f64, f64)| (Point2::new(along + x * c - y * s, x * s + y * c), 0.0));
            vec![bulge_loop(corners.to_vec())]
        });
        let stack = stacked_at(&[0.0, 1.0, 2.0]);
        let order = sweep::LoftMatch::InOrder;
        let loft = sweep::loft_body::<f64>(&sections, &stack, &order, 2, tol()).unwrap();
        finished("loft", loft.body.into_body(), tol())
    }

    /// The quadratic through the three sections at the height `z`, and its
    /// slope.
    fn at(self, z: f64) -> ((f64, f64), (f64, f64)) {
        let weights = [
            (0.5 * (z - 1.0) * (z - 2.0), z - 1.5),
            (z * (2.0 - z), 2.0 - 2.0 * z),
            (0.5 * z * (z - 1.0), z - 0.5),
        ];
        let mut sum = ((0.0, 0.0), (0.0, 0.0));
        for (i, (w, d)) in weights.into_iter().enumerate() {
            let (x, y) = self.section(i);
            sum.0 = (sum.0.0 + w * x, sum.0.1 + w * y);
            sum.1 = (sum.1.0 + d * x, sum.1.1 + d * y);
        }
        sum
    }

    /// The volume and the area of the part between two heights, integrated
    /// from the sections alone.
    fn measures(self, lo: f64, hi: f64) -> (f64, f64) {
        assert!(self.lean == 0.0, "a leaning wall's area is not this one");
        // Of degree four in z, which three points integrate exactly.
        let face = |z| {
            let ((x, y), _) = self.at(z);
            4.0 * (x * x + y * y)
        };
        // One wall: the side (u, −1) of the square, u from −1 to 1.
        let wall = |z| {
            let ((x, y), (dx, dy)) = self.at(z);
            simpson(-1.0, 1.0, |u| {
                let up = (dx * u + dy, dy * u - dx);
                (x * x + y * y + (x * up.1 - y * up.0).powi(2)).sqrt()
            })
        };
        let area = face(lo) + face(hi) + 4.0 * simpson(lo, hi, wall);
        (gauss(lo, hi, face), area)
    }
}

/// Gauss's rule on three points, exact to degree five.
fn gauss(lo: f64, hi: f64, f: impl Fn(f64) -> f64) -> f64 {
    let (mid, half) = (0.5 * (lo + hi), 0.5 * (hi - lo));
    let off = 0.6f64.sqrt() * half;
    half / 9.0 * (8.0 * f(mid) + 5.0 * (f(mid - off) + f(mid + off)))
}

fn simpson(lo: f64, hi: f64, f: impl Fn(f64) -> f64) -> f64 {
    let n = 200;
    let h = (hi - lo) / f64::from(n);
    let at = |i: i32| f(lo + h * f64::from(i));
    let inner: f64 = (1..n)
        .map(|i| at(i) * if i % 2 == 1 { 4.0 } else { 2.0 })
        .sum();
    h / 3.0 * (at(0) + inner + at(n))
}

/// The part of `loft` between two heights.
fn between(loft: &AtRestBody<f64>, lo: f64, hi: f64) -> AtRestBody<f64> {
    let slab = brick::<f64>((-5.0, 5.0), (-5.0, 5.0), (lo, hi), tol());
    built(topo::intersect(loft, &finished("slab", slab, tol()), tol()))
}

fn built(result: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    match result {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{other:?}"),
    }
}

fn nary(members: &[&AtRestBody<f64>]) -> Result<AtRestBody<f64>, NaryEnd> {
    let members: Vec<NaryMember<f64>> = (members.iter().zip(0u32..))
        .map(|(&body, rank)| NaryMember { body, rank })
        .collect();
    let run = topo::nary_boolean(NaryOp::Union, &members, SweepStrategy::Realized, tol());
    match run.end {
        NaryEnd::Built => {
            let last = run.steps.into_iter().last().unwrap().body;
            Ok(last.into_finished().unwrap().body)
        }
        refused => Err(refused),
    }
}

/// Holds `body` to `solids` solids of six walls each, of the volume and area
/// `want`, each within its reading's own pad, and to a closed mesh.
fn holds(what: &str, body: &AtRestBody<f64>, solids: usize, want: (f64, f64)) {
    let cells = [
        body.solids().count(),
        body.faces().count(),
        body.edges().count(),
        body.vertices().count(),
    ];
    assert_eq!(cells, [1, 6, 12, 8].map(|n| n * solids), "{what}");
    let read = topo::test_support::pinned_volume(what, body, tol());
    // What the sum in `measures` rounds by.
    let rounding = 1e-12;
    let off = (read.volume - want.0, read.surface_area - want.1);
    assert!(
        off.0.abs() <= read.volume_pad + rounding,
        "{what}: volume {off:?} off, {read:?}"
    );
    assert!(
        off.1.abs() <= read.area_pad + rounding,
        "{what}: area {off:?} off, {read:?}"
    );
    let mesh = mesh::tessellate(body, 1e-2, tol()).unwrap();
    mesh::validate::check_mesh(&mesh).unwrap();
}

/// `shape` cut at 0.6 and 1.3, its pieces united in `order` as one n-ary
/// union.
fn unites(shape: Shape, order: [usize; 3]) {
    let loft = shape.loft();
    let pieces = [(-5.0, 0.6), (0.6, 1.3), (1.3, 5.0)].map(|(lo, hi)| between(&loft, lo, hi));
    let whole = nary(&order.map(|i| &pieces[i])).unwrap_or_else(|end| panic!("{order:?}: {end:?}"));
    holds(&format!("{order:?}"), &whole, 1, shape.measures(0.0, 2.0));
}

/// The two parts of `shape` below 0.7 and above a gap of `gap` ε over it.
fn ends(shape: Shape, gap: f64) -> [AtRestBody<f64>; 2] {
    let loft = shape.loft();
    let hi = 0.7 + gap * tol().eps();
    [between(&loft, -5.0, 0.7), between(&loft, hi, 5.0)]
}

/// **The three pieces are the loft again in every order**: its cells, volume
/// and area, and a closed mesh. Red where such a pair is read by
/// the whole wall, where the fold isn't handed that the two stand apart, or
/// where a wall merged from both ends is held against the far end's cap.
macro_rules! orders {
    ($($name:ident: $shape:ident $order:expr;)*) => {
        $(#[test] fn $name() { unites($shape, $order); })*
    };
}

orders! {
    a_barrels_pieces_unite_from_the_bottom_up: BARREL [0, 1, 2];
    a_barrels_pieces_unite_from_the_top_down: BARREL [2, 1, 0];
    a_barrels_pieces_unite_from_the_middle_down: BARREL [1, 0, 2];
    a_barrels_pieces_unite_from_the_middle_up: BARREL [1, 2, 0];
    a_barrels_ends_unite_and_then_the_middle: BARREL [0, 2, 1];
    a_barrels_ends_unite_top_first_and_then_the_middle: BARREL [2, 0, 1];
    a_twists_pieces_unite_from_the_bottom_up: TWIST [0, 1, 2];
    a_twists_ends_unite_and_then_the_middle: TWIST [0, 2, 1];
}

/// **Two ends half a tolerance apart are one solid**, the loft's, whichever
/// is first.
#[test]
fn two_ends_half_a_tolerance_apart_are_one_solid() {
    let [low, high] = ends(TWIST, 0.5);
    for (x, y) in [(&low, &high), (&high, &low)] {
        let whole = built(topo::union(x, y, tol()));
        holds("half a tolerance", &whole, 1, TWIST.measures(0.0, 2.0));
    }
}

/// **Two ends a few tolerances apart refuse**, whichever is first: neither one
/// solid nor two. *Not yet*:
/// `work/sectarms/two-parts-of-a-spline-wall-a-few-tolerances-apart-refuse.md`.
#[test]
fn two_ends_a_few_tolerances_apart_refuse() {
    use BooleanErrorKind::{CurvedPierceEscalated, Escalated, JoinUndecided};
    for (gap, kind) in [
        (0.9, JoinUndecided),
        (1.1, CurvedPierceEscalated),
        (3.0, CurvedPierceEscalated),
        (9.0, CurvedPierceEscalated),
        (11.0, Escalated),
    ] {
        let [low, high] = ends(BARREL, gap);
        for (x, y) in [(&low, &high), (&high, &low)] {
            let refused = topo::union(x, y, tol()).map(|_| ()).unwrap_err();
            assert_eq!(refused.kind(), kind, "{gap} ε: {refused:?}");
        }
    }
}

/// How many ε two ends stand apart that are read as two solids: at the least ε
/// a gap of 30 is still in band ([`a_thin_middle_unites_with_its_ends_where_it_is_read`]).
fn wide() -> f64 {
    if tol().eps() < 1e-11 { 100.0 } else { 30.0 }
}

/// **Two ends that stand clear of each other are two solids**, whichever is
/// first.
#[test]
fn two_ends_clear_of_each_other_are_two_solids() {
    let hi = 0.7 + wide() * tol().eps();
    let ((v, a), (w, b)) = (BARREL.measures(0.0, 0.7), BARREL.measures(hi, 2.0));
    let [low, high] = ends(BARREL, wide());
    for (x, y) in [(&low, &high), (&high, &low)] {
        let two = built(topo::union(x, y, tol()));
        holds("two solids", &two, 2, (v + w, a + b));
    }
}

/// **The low end of one loft and the high end of another, clear of each other,
/// are two solids**, whichever is first. Their walls are of two surfaces, which
/// near each other between the two ends. Red where the walls' section is read
/// before the faces are asked whether they stand apart: it refuses.
#[test]
fn ends_of_two_lofts_clear_of_each_other_are_two_solids() {
    let low = between(&BARREL.loft(), -5.0, 0.7);
    let high = between(&TWIST.loft(), 1.4, 5.0);
    let ((v, a), (w, b)) = (BARREL.measures(0.0, 0.7), TWIST.measures(1.4, 2.0));
    for (x, y) in [(&low, &high), (&high, &low)] {
        let two = built(topo::union(x, y, tol()));
        holds("ends of two lofts", &two, 2, (v + w, a + b));
    }
}

/// **Two ends clear of each other have no section to read**, though a wall of
/// one and a wall of the other are one surface, or two that meet along a corner
/// of the loft. Nine tolerances apart they are not shown to be clear, and every
/// pair of walls on one surface or on neighbours is read. Red where the section
/// is read before the faces are asked, or where they are parted in band.
#[test]
fn two_ends_clear_of_each_other_have_no_section_to_read() {
    // The pairs read, and how many of them are of two walls.
    let read = |x: &AtRestBody<f64>, y: &AtRestBody<f64>| {
        let read = topo::test_support::no_event_section_report(x, y, &[], tol()).unwrap();
        let wall = |body: &AtRestBody<f64>, face| {
            let kind = topo::readback::face_carrier_kind(body, face).unwrap();
            kind == geom::SurfaceKind::Nurbs
        };
        let walls = read.iter().filter(|(f, g, _)| wall(x, *f) && wall(y, *g));
        (read.len(), walls.count())
    };
    for shape in [BARREL, TWIST, LEANING] {
        let [low, high] = ends(shape, wide());
        assert_eq!([read(&low, &high), read(&high, &low)], [(0, 0); 2]);
    }
    let [low, high] = ends(BARREL, 9.0);
    // Four on one surface, and eight on neighbours.
    assert_eq!(read(&low, &high).1, 12);
}

/// **An end against two pieces of its loft, one that it touches and one
/// clear of it**: each wall of the end has a wall of either piece on its own
/// surface. The piece it touches is read as it is alone, and glues to it; the
/// other stays a solid of its own. Red where a pair of faces shown apart
/// answers for another pair of the same two surfaces.
#[test]
fn an_end_unites_with_the_piece_it_touches_beside_one_clear_of_it() {
    let loft = BARREL.loft();
    let [low, near, far] =
        [(-5.0, 0.7), (0.7, 1.0), (1.3, 5.0)].map(|(lo, hi)| between(&loft, lo, hi));
    let mut two = topo::Assembling::<f64>::new();
    for solid in [&near, &far] {
        two.graft_finished(solid, None, tol()).unwrap();
    }
    let two = topo::finish_assembled(two.close(), tol()).unwrap().body;
    // The outcomes, whatever the faces are called.
    let read = |x: &AtRestBody<f64>, y: &AtRestBody<f64>| {
        let read = topo::test_support::section_report(topo::BooleanOp::Union, x, y, tol());
        let mut said: Vec<String> = read.unwrap().into_iter().map(|(.., said)| said).collect();
        said.sort();
        said
    };
    let alone = read(&low, &near);
    assert!(!alone.is_empty());
    assert_eq!(read(&low, &two), alone);
    let ((v, a), (w, b)) = (BARREL.measures(0.0, 1.0), BARREL.measures(1.3, 2.0));
    for (x, y) in [(&low, &two), (&two, &low)] {
        let whole = built(topo::union(x, y, tol()));
        holds("an end and the piece it touches", &whole, 2, (v + w, a + b));
    }
    let left = built(topo::subtract(&low, &two, tol()));
    holds(
        "an end less two pieces",
        &left,
        1,
        BARREL.measures(0.0, 0.7),
    );
}

/// **A middle 100 tolerances thick unites with its two ends**, taken last.
/// One of 30 refuses: at the least ε the ends are not read apart, and above it
/// the join does not say which side of the thin middle a loop bounds. *Not
/// yet*: `work/sectarms/a-middle-thirty-tolerances-thick-does-not-unite-with-its-ends.md`.
#[test]
fn a_thin_middle_unites_with_its_ends_where_it_is_read() {
    let loft = BARREL.loft();
    let pieces = |gap: f64| {
        let hi = 0.7 + gap * tol().eps();
        [(-5.0, 0.7), (hi, 5.0), (0.7, hi)].map(|(lo, hi)| between(&loft, lo, hi))
    };
    let [low, high, middle] = pieces(100.0);
    let whole = nary(&[&low, &high, &middle]).unwrap();
    holds("a thin middle", &whole, 1, BARREL.measures(0.0, 2.0));

    let [low, high, middle] = pieces(30.0);
    let Err(NaryEnd::Refused(refused)) = nary(&[&low, &high, &middle]) else {
        panic!("a middle of 30 ε is refused")
    };
    let error = match (tol().eps() < 1e-11, refused) {
        (true, NaryRefusal::Judgement { a: 0, b: 1, error }) => {
            assert_eq!(error.kind(), BooleanErrorKind::Escalated, "{error:?}");
            return;
        }
        (false, NaryRefusal::Step { member: 2, error }) => error,
        (_, other) => panic!("{other:?}"),
    };
    assert_eq!(error.kind(), BooleanErrorKind::Join, "{error:?}");
}

/// Holds `body` to one solid of the volume `want`, within `loose` past its
/// reading's own pad, and to a closed mesh.
fn one_solid(what: &str, body: &AtRestBody<f64>, want: f64, loose: f64) {
    assert_eq!(body.solids().count(), 1, "{what}");
    let read = topo::test_support::pinned_volume(what, body, tol());
    let off = (read.volume - want).abs();
    assert!(
        off <= read.volume_pad + loose + 1e-12,
        "{what}: {off:e} off {want}, {read:?}"
    );
    let mesh = mesh::tessellate(body, 1e-2, tol()).unwrap();
    mesh::validate::check_mesh(&mesh).unwrap();
}

/// **The two ends joined by a post through them, and then the middle**: the
/// post takes in both ends, which the first step showed apart. Red where two
/// ends shown apart are taken for two that meet, as the row below is.
#[test]
fn a_barrels_ends_unite_with_a_post_and_then_the_middle() {
    let loft = BARREL.loft();
    let [low, middle, high] =
        [(-5.0, 0.6), (0.6, 1.3), (1.3, 5.0)].map(|(lo, hi)| between(&loft, lo, hi));
    let post = brick::<f64>((-0.4, 0.3), (-0.35, 0.45), (-1.0, 3.0), tol());
    let post = finished("post", post, tol());
    let whole = nary(&[&low, &high, &post, &middle]).unwrap();
    // The post stands out one above and one below.
    let want = BARREL.measures(0.0, 2.0).0 + 0.7 * 0.8 * 2.0;
    one_solid("the ends, the post, the middle", &whole, want, 0.0);
}

/// **Two ends of a straight loft joined by a ball between them**, no edge of
/// which meets either.
#[test]
fn a_flat_lofts_ends_are_joined_by_a_ball() {
    let loft = FLAT.loft();
    let (low, high) = (between(&loft, -5.0, 0.9), between(&loft, 1.1, 5.0));
    let centre = geom_core::Vec3::new(0.1, 0.05, 1.0);
    let ball = sweep::test_support::ball_poled_z(0.3, centre, tol());
    let two = built(topo::union(&low, &high, tol()));
    let one = built(topo::union(&two, &finished("ball", ball, tol()), tol()));
    // Of the ball, what lies within 0.1 of its middle.
    let zone = core::f64::consts::PI * 2.0 * (0.09 * 0.1 - 0.001 / 3.0);
    one_solid("two ends and a ball", &one, 7.2 + zone, 0.0);
}

/// **A face merged from the low end and the middle, against a face of the low
/// end's own operand that nears the middle's wall.** The operand holds the low
/// end and what is left of a block round the loft higher up: two solids apart,
/// though the block's cut wall is the loft's. The middle, with a bar through
/// the block, joins them. At rest on the middle's wall the two are one body.
/// Up to ε off it they rest on it still, and are that body or refuse; from
/// there to 30 ε each refuses.
fn the_middle_joins_a_low_end_and_a_block_round_it(shape: Shape, want: f64) {
    let loft = shape.loft();
    let (low, middle) = (between(&loft, -5.0, 0.7), between(&loft, 0.7, 1.4));
    let block = |x, y, z| finished("block", brick::<f64>(x, y, z, tol()), tol());
    let round = block((0.2, 3.0), (-3.0, 3.0), (0.9, 1.9));
    let round = built(topo::subtract(&round, &loft, tol()));
    let bar = block((-0.3, 1.5), (-0.2, 0.2), (1.0, 1.1));
    let middle = built(topo::union(&middle, &bar, tol()));
    for gap in [0.0, 0.3, 0.9, 3.0, 9.0, 11.5, 30.0] {
        let off = geom_core::Vec3::new(gap * tol().eps(), 0.0, 0.0);
        let off = geom_core::test_support::rigid(&geom_core::Affine3::translation(off), tol());
        let round = topo::transform_rigid(&round, &off).unwrap();
        let mut two = topo::Assembling::<f64>::new();
        for solid in [&low, &finished("round", round, tol())] {
            two.graft_finished(solid, None, tol()).unwrap();
        }
        let two = topo::finish_assembled(two.close(), tol()).unwrap().body;
        for (x, y) in [(&two, &middle), (&middle, &two)] {
            let joined = topo::union(x, y, tol());
            if gap > 0.0 && joined.is_err() {
                continue;
            }
            assert!(gap < 1.0, "{gap} ε off: {joined:?}");
            // What the block's walls, some two square units, moved over.
            let loose = 4.0 * gap * tol().eps();
            one_solid(&format!("{gap} ε off"), &built(joined), want, loose);
        }
    }
}

#[test]
fn a_flat_middle_joins_its_low_end_and_a_block_round_it() {
    // The loft to 1.4, and the block less a wall 0.8 thick inside it.
    let want = 4.0 * 1.4 + 2.8 * 6.0 - 0.8 * 2.0;
    the_middle_joins_a_low_end_and_a_block_round_it(FLAT, want);
}

#[test]
fn a_leaning_middle_joins_its_low_end_and_a_block_round_it() {
    // The loft puts its middle station where the way along its corners does,
    // and z and x are quadratics through the three.
    let (first, second) = (1f64.hypot(LEANING.lean), 1f64.hypot(3.0 * LEANING.lean));
    let mid = first / (first + second);
    let through = |at_mid: f64, end: f64| {
        let square = (at_mid - end * mid) / (mid * mid - mid);
        (square, end - square)
    };
    let (z2, z1) = through(1.0, 2.0);
    let (x2, x1) = through(LEANING.lean, 4.0 * LEANING.lean);
    let at = |z: f64| ((z1 * z1 + 4.0 * z2 * z).sqrt() - z1) / (2.0 * z2);
    // Of degree three.
    let past = gauss(at(0.9), at(1.9), |t| {
        (x2 * t * t + x1 * t) * (2.0 * z2 * t + z1)
    });
    let want = 4.0 * 1.4 + 2.8 * 6.0 - (0.8 + past) * 2.0;
    the_middle_joins_a_low_end_and_a_block_round_it(LEANING, want);
}
