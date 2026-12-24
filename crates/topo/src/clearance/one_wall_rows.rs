//! **Two faces of one spline wall read in the wall's one chart**
//! ([`injective::one_wall`]), on the barrel's two wall faces about the
//! generator at `u = 0.95`: the pair is certified where the wall is one to one
//! over the hull of both cells and the faces end on the line they share, to
//! its own error; and on no less.

use super::{Cell, Side, Which, Windows, ball_of, one_spline_wall, piece_of, witness_band};
use crate::injective::{self, FacePoses, Local, Near, Shared};
use crate::test_support::{barrel, barrel_solid};
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Tol};

/// Which of a rectangle's two channels each range is over: `u`, then `v`.
type Rect = ((f64, f64), (f64, f64));

/// Whether the arm certifies the wall over `[0.3, 0.95]` in the cell `a`
/// against the one across the seam in `b`, a rectangle of its own lap, its
/// boundary put by `doctor` first; and whether the wall is one to one over
/// each of the two cells by itself.
fn read(a: Rect, b: Rect, doctor: impl FnOnce(&mut injective::Boundary)) -> (bool, [bool; 2]) {
    let band = witness_band();
    let body = barrel_solid(&barrel(1.0, 0.0), (0.3, 0.95), Tol::witness());
    let of = crate::geometric(&body, Tol::witness()).expect("tier 3 passes the barrel");
    let wall = |k: &crate::FaceKey| {
        body.proven_face(*k)
            .surface()
            .is_ok_and(|s| s.spline_chart().is_some())
    };
    let faces: Vec<_> = body.faces().map(|(k, _)| k).filter(wall).collect();
    let Windows { mut of } = Side::windows_of(&of, faces, Which::First, band).expect("windows");
    let [x, y] = of.as_mut_slice() else {
        panic!("the barrel's wall is two faces");
    };
    doctor(&mut y.boundary);
    let shared = Shared::of(&x.boundary, &y.boundary, false);
    let (ca, cb) = (Cell::on(x, a.0, a.1), Cell::on(y, b.0, b.1));
    let la = Local::of(&x.boundary, ball_of(&x.surface, ca), band);
    let lb = Local::of(&y.boundary, ball_of(&y.surface, cb), band);
    let near = Near::of(&shared, &la, &lb);
    assert!(!near.is_empty(), "the cells hold the generator they share");
    let periods = one_spline_wall((x, y), (&ca, &cb), band).expect("one record");
    let (px, py) = (piece_of(x, ca, &la), piece_of(y, cb, &lb));
    let poses = (FacePoses::default(), FacePoses::default());
    (
        injective::one_wall(
            (&px, &py),
            &near,
            (periods, |at| x.past_its_net(at, band)),
            band,
            (&poses.0, &poses.1),
        ),
        [
            injective::monotone(&x.surface, a.0, a.1),
            injective::monotone(&y.surface, b.0, b.1),
        ],
    )
}

/// The two cells `wide` in `u` to either side of the generator, at
/// mid-height, each where its own face's window has it: the first ends at
/// 0.95, and the second starts a lap back, at −0.05.
fn beside(wide: f64) -> (Rect, Rect) {
    let v = (0.4, 0.6);
    (
        ((0.95 - wide, 0.95 + 0.1 * wide), v),
        ((-0.05 - 0.1 * wide, -0.05 + wide), v),
    )
}

/// `y`'s line on the generator moved `by` metres into the other face: its
/// iso value, its image's two ends and the face's chart extent.
fn past_the_line(by: f64) -> impl FnOnce(&mut injective::Boundary) {
    move |b| {
        // The wall runs about `2π` metres in one lap of `u`.
        let by = by / core::f64::consts::TAU;
        let at = |x: f64| Interval::from_bounds(x, x);
        let by = at(by);
        let own = |hulls: &mut [(f64, f64); 2]| hulls[0].0 = (at(hulls[0].0) - by).lo();
        b.extent.iter_mut().for_each(own);
        b.unmet.iter_mut().for_each(|h| own(&mut h.own));
        if let Some(u) = &mut b.loops[0] {
            u.0 = (at(u.0) - by).lo();
        }
        for rim in &mut b.edges {
            for u in &mut rim.uses {
                let Some(iso) = u.iso.as_mut() else { continue };
                let line = super::mid_of(iso.at);
                if iso.held == injective::Axis::U && (line + 0.05).abs() < 1e-9 {
                    iso.at = iso.at - by;
                    for end in u.image.iter_mut().flatten() {
                        end.x = end.x - by;
                    }
                }
            }
        }
    }
}

/// The two faces beside the line they share are certified, a lap apart as
/// their windows have them.
///
/// *Breaks if* the second cell isn't laid in the first one's lap.
#[test]
fn two_faces_of_one_wall_are_certified_beside_their_line() {
    let (a, b) = beside(0.02);
    assert_eq!(read(a, b, |_| {}).0, true);
}

/// **Two faces that overlap past their line are not certified**, by 3 ε or
/// by 30; by a tenth of ε, the line's own error, they are.
///
/// *Breaks if* the overlap is not decided, or is levered in the chart's units
/// and not in metres.
#[test]
fn two_faces_that_overlap_past_their_line_are_not_certified() {
    let eps = Tol::witness().eps();
    let (a, b) = beside(0.02);
    let past = |by: f64| read(a, b, past_the_line(by * eps)).0;
    assert_eq!(
        [0.1, 3.0, 30.0].map(past),
        [true, false, false],
        "overlaps of a tenth of ε, 3 ε and 30 ε"
    );
}

/// **The wall must be one to one over the hull of both cells**, not over each
/// alone: two cells of a twelfth of the turn each.
#[test]
fn two_cells_one_to_one_each_alone_are_not_certified() {
    let (a, b) = beside(0.08);
    let (certified, alone) = read(a, b, |_| {});
    assert_eq!((certified, alone), (false, [true, true]));
}

/// **Two cells that touch where both faces run on are not certified**: the
/// second face starts a hundredth of the turn past their line, over the first
/// one, and the cells meet at one height, on a side that is no edge of either.
///
/// *Breaks if* two rectangles that end on one line are taken to end on an edge
/// the faces share.
#[test]
fn two_cells_that_touch_inside_both_faces_are_not_certified() {
    let a = ((0.93, 0.95), (0.4, 0.5));
    let b = ((-0.05, -0.03), (0.5, 0.6));
    let over = past_the_line(0.01 * core::f64::consts::TAU);
    assert_eq!(read(a, b, over), (false, [true, true]));
}

/// **Two faces of two senses that share an edge lie over each other**, on one
/// side of it, and are not certified.
#[test]
fn two_faces_of_two_senses_are_not_certified() {
    let (a, b) = beside(0.02);
    assert!(!read(a, b, |b| b.sense = b.sense.reversed()).0);
}
