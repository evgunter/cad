//! **Two faces whose carriers touch along a line are glued only where the faces
//! meet**: a quarter of a rod's wall and a flat, or two quarters of two walls,
//! can each stand off the line that their carriers share.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom_core::k_stats::{Bracket, CandidateRead, Mark, Verdict};
use geom_core::sym::with_session;
use geom_core::{Bounds, Decide, Interval, ParamSymbol, Point2, Sym, SymBudget, Tol};
use sweep::test_support::prism_at;
use topo::{AtRestPolicy, BooleanResult};

/// `body`, finished.
fn finished<T: AtRestPolicy + Decide>(body: topo::Body<T>) -> Arc<T::Finished> {
    let tol = Tol::witness();
    let leaf = T::leaf(topo::Built::of(body), tol).expect("a leaf");
    topo::take::<T>(&Arc::new(leaf), tol).expect("a finished body")
}

/// A rod of four quarter walls about `(x, y)`, from `z0`, `h` tall.
fn rod<T: AtRestPolicy + Decide>((x, y): (f64, f64), r: f64, z0: f64, h: f64) -> Arc<T::Finished> {
    let k = T::from_f64;
    let quarter = k((core::f64::consts::PI / 8.0).tan());
    let at = |x: f64, y: f64| (Point2::new(k(x), k(y)), quarter);
    let rim = vec![at(x + r, y), at(x, y + r), at(x - r, y), at(x, y - r)];
    finished::<T>(prism_at(rim, k(z0), k(h), Tol::witness()))
}

/// What a certificate compares of a union's record, how many readings it left
/// open, and the faces, edges and vertices of the body.
type United = ((Vec<Verdict>, Vec<Mark>), usize, [usize; 3]);

/// The rod of radius 0.25 about `(1.25, 1.75)`, and a wedge whose flat on
/// `x = 1` touches the rod's cylinder along `y = 1.75` and ends at
/// `y = 1.5 + v`. The two are 0.1 apart, and their boxes part at `v = 0`.
fn beside<T: AtRestPolicy + Decide + Bounds>(v: T) -> United {
    let k = T::from_f64;
    let rod = rod::<T>((1.25, 1.75), 0.25, 0.5, 1.5);
    let at = |x: f64, y: T| (Point2::new(k(x), y), T::zero());
    let flat = vec![at(1.0, k(0.5)), at(2.0, k(0.5)), at(1.0, k(1.5) + v)];
    let wedge = finished::<T>(prism_at(flat, k(0.0), k(1.5), Tol::witness()));
    let (rod, wedge): (&T::Finished, &T::Finished) = (&rod, &wedge);
    let bracket = Bracket::open();
    let united = topo::union(rod, wedge, Tol::witness());
    let record = bracket.finish();
    let Ok(BooleanResult::Body(out)) = united else {
        panic!("the two unite");
    };
    let body = &out.body;
    let cells = [
        body.faces().count(),
        body.edges().count(),
        body.vertices().count(),
    ];
    let undecided = record.escalations.len();
    ((record.verdicts, record.marks), undecided, cells)
}

/// **Two bodies that never touch leave one record on both sides of the slide at
/// which their boxes part, and over a box that holds it.** Red where the glue
/// door glues the flat and the quarter wall whose carriers touch.
#[test]
fn a_flat_that_ends_short_of_the_touch_is_glued_to_nothing() {
    let half = 1e-4;
    let member = beside(-half);
    assert_eq!(member.1, 0, "a member whose boxes miss");
    assert_eq!(beside(half), member, "a member whose boxes meet");
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let over = || {
        let v = ParamSymbol::new(test_utils::symbol_id("slide"));
        let box_ = Interval::from_bounds(-half, half);
        beside(Sym::param_over(v, box_, -half, half))
    };
    let (leaf, _) = with_session(budget, over);
    assert_eq!(leaf, member, "over the box");
}

/// **A rod that touches the wall of a thicker one from inside unites with it**,
/// in either order, at rest and at the volume of the two less what they share.
/// Two pairs of their quarter walls meet along the line, and the others stand
/// apart. Red where those are glued too: the union is refused.
#[test]
fn a_rod_inside_a_rod_touches_its_wall_and_unites() {
    let (tol, pi) = (Tol::witness(), core::f64::consts::PI);
    let disc = rod::<f64>((0.75, 1.25), 0.75, 1.0, 0.5);
    let pin = rod::<f64>((0.75, 0.75), 0.25, 0.0, 2.0);
    let want = pi * 0.75 * 0.75 * 0.5 + pi * 0.25 * 0.25 * 1.5;
    for (a, b) in [(&disc, &pin), (&pin, &disc)] {
        let united = topo::union(&**a, &**b, tol);
        let Ok(BooleanResult::Body(out)) = united else {
            panic!("the pin through the disc: {united:?}");
        };
        let at_rest = topo::validate_pseudomanifold(&out.body, out.contacts(), tol);
        assert!(at_rest.is_ok(), "{at_rest:?}");
        let mass =
            topo::mass_properties(&out.body, tol, topo::test_support::pinned_resolution(tol));
        let got = mass.expect("the body measures").enclosure.volume;
        assert!((got - want).abs() < 1e-6, "{got} against {want}");
    }
}

/// **A block whose tab holds the touch between two of the points that the door
/// asks is glued, and unites.** A rod's wall touches the plane `x = 1` along
/// `y = 0`; the block's face there comes to the line at its tab alone, over `z`
/// from 0.3 to 0.4 of the 0 to 1 that both run. No direction parts the two. Red
/// where such a pair is taken for one shown apart: the union is refused.
#[test]
fn a_tab_that_holds_the_touch_is_glued_and_unites() {
    let tol = Tol::witness();
    let rod = rod::<f64>((0.75, 0.0), 0.25, 0.0, 1.0);
    let outline = [
        (0.5, 0.0),
        (1.0, 0.0),
        (1.0, 1.0),
        (0.5, 1.0),
        (0.5, 0.4),
        (-0.5, 0.4),
        (-0.5, 0.3),
        (0.5, 0.3),
    ];
    let outline = outline.map(|(y, z)| (Point2::new(y, z), 0.0)).to_vec();
    let laid = geom_core::RigidMotion::axes_yz(geom_core::Point3::origin());
    let block = topo::transform_rigid(&prism_at(outline, 1.0, 1.0, tol), &laid).unwrap();
    let block = finished::<f64>(block);
    let united = topo::union(&*rod, &*block, tol);
    let Ok(BooleanResult::Body(out)) = united else {
        panic!("the rod and the block: {united:?}");
    };
    let mass = topo::mass_properties(&out.body, tol, topo::test_support::pinned_resolution(tol));
    let got = mass.expect("the body measures").enclosure.volume;
    let want = core::f64::consts::PI * 0.25 * 0.25 + 0.6;
    assert!((got - want).abs() < 1e-6, "{got} against {want}");
}

/// How many face pairs the glue door reads to stand, of the rod of radius 0.25
/// about `(1.25, 1.75)` and a block whose flat on `x = 1` ends `gap` short of
/// the line `y = 1.75`, where the rod's cylinder touches it. Two quarter walls
/// end on that line.
fn standing<T: AtRestPolicy + Decide + Bounds>(gap: f64) -> usize {
    let k = T::from_f64;
    let rod = rod::<T>((1.25, 1.75), 0.25, 0.5, 1.5);
    let at = |x: f64, y: f64| (Point2::new(k(x), k(y)), T::zero());
    let end = 1.75 - gap;
    let sides = vec![at(0.0, 0.5), at(1.0, 0.5), at(1.0, end), at(0.0, end)];
    let block = finished::<T>(prism_at(sides, k(0.0), k(1.5), Tol::witness()));
    let (rod, block): (&T::Finished, &T::Finished) = (&rod, &block);
    let bracket = Bracket::open();
    let _united = topo::union(rod, block, Tol::witness());
    let marks = bracket.finish().marks;
    let stands = |m: &&Mark| {
        m.site.name == "bool_glue_pairs"
            && matches!(m.candidate(), Some((CandidateRead::Stands, _)))
    };
    marks.iter().filter(stands).count()
}

/// **A touch along an edge of both faces glues, and a gap past the band glues
/// nothing**, at a value and at an interval alike. The flat ends half the
/// band's zero short of the line, or just past the band's escalation.
/// Red where a touch at an edge is read as none, and where a gap is not read.
#[test]
fn a_touch_along_an_edge_glues_and_a_gap_past_the_band_does_not() {
    let eps = Tol::witness().eps();
    for (gap, glued) in [(0.5, 2), (11.0, 0)] {
        let gap = gap * eps;
        assert_eq!(standing::<f64>(gap), glued, "{gap:e} short, at a value");
        assert_eq!(standing::<Interval>(gap), glued, "{gap:e}, at an interval");
    }
}
