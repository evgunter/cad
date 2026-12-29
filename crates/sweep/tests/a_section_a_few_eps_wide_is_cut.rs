//! **A section a few ε wide is cut** (`docs/DESIGN.md`
//! `[topology.operators]`, "Which way a loop turns"). The section is a
//! strip 1.5ε to 14ε wide and many times as long, and which way its loops
//! turn is read by the one reader (`splitting::section_loops::loop_sense`).
//!
//! Where that reads, the section is measured, and what the split does then
//! is held to its verdict: a piece it hands back is finished at rest, of
//! its own volume, and right in every Boolean that builds on it, and what
//! it or a Boolean refuses is refused for what is undecided of the piece,
//! never as a defect of the kernel. Where it does not read the split
//! refuses with the reader's reason and what helps.
//!
//! The strips taper to their ends. A strip whose *short* side is an edge
//! of the section is refused under 10ε by an earlier decision, which side
//! of the plane a vertex lies on.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::recourse::Reading;
use geom_core::{
    Bounds, CertifiedBounds, Decide, Interval, KERNEL_DEFECT_ENDING, Point2, Point3, Tol, Vec3,
};
use sweep::test_support::{brick, prism};
use topo::splitting::{SplitError, SplitFinishError, SplitPart, SplitResult, split};
use topo::test_support::{VolumeOracle, finished, split_plane};
use topo::{
    AtRestBody, AtRestPolicy, BooleanOp, CertifiedPolicy, LoopTurnWhy, SectionError, SplitPlane,
};

/// How steeply a roof falls away from the strip's edge.
const FALL: f64 = 0.01;
/// How steeply the two roofs of [`Strip::Corner`] fall along it.
const TAPER: f64 = 0.01;

/// The body cut, and what bounds the strip its section is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Strip {
    /// A corner of a brick where two roofs meet a wall, cut just past it:
    /// three segments, the longest `200w`.
    Corner,
    /// The sharp edge where one roof meets a cylinder's wall, cut just
    /// past its lowest point: a segment and an arc, `√(8w)` long.
    Edge,
    /// A wall `w` thick with one flat side and one round, cut across: a
    /// segment and an arc, `10⁴ε` long.
    Wall,
}

impl Strip {
    /// The strip's area where it is `w` wide.
    fn area(self, w: f64, tol: Tol) -> f64 {
        match self {
            Self::Corner => w * w / TAPER,
            // The disc's segment of sagitta `w`, to a part in `w`.
            Self::Edge => 4.0 / 3.0 * w * (2.0 * w).sqrt(),
            Self::Wall => 2.0 / 3.0 * w * 1.0e4 * tol.eps(),
        }
    }

    /// The height of the cut whose section is `w` wide.
    fn at(self, w: f64) -> f64 {
        match self {
            Self::Corner | Self::Edge => 1.0 + w / FALL,
            Self::Wall => 0.5,
        }
    }

    fn plane<T: Decide>(self, w: f64, tol: Tol) -> SplitPlane<T> {
        let at = Point3::new(T::zero(), T::zero(), T::from_f64(self.at(w)));
        split_plane(at, Vec3::unit_z(), tol)
    }

    /// The body whose section is `w` wide.
    fn body<T: Decide + AtRestPolicy>(self, w: f64, tol: Tol) -> T::Finished {
        let vert = |x: f64, bulge: f64| {
            let p = Point2::new(T::from_f64(x), T::zero());
            (p, T::from_f64(bulge))
        };
        let (blank, at_y, slopes): (_, f64, &[f64]) = match self {
            Self::Corner => (
                brick::<T>((0.0, 1.0), (0.0, 1.0), (0.0, 2.0), tol),
                0.5,
                &[TAPER, -TAPER],
            ),
            Self::Edge => {
                let disc = vec![vert(1.0, 1.0), vert(-1.0, 1.0)];
                (prism(disc, T::from_f64(2.0), tol), 0.0, &[0.0])
            }
            Self::Wall => {
                let c = 1.0e4 * tol.eps();
                let lens = vec![vert(0.0, 0.0), vert(c, 2.0 * w / c)];
                (prism(lens, T::one(), tol), 0.0, &[])
            }
        };
        let mut body = finished("the blank", blank, tol);
        for slope in slopes {
            let n = Vec3::new(-T::one(), T::from_f64(*slope), -T::from_f64(FALL));
            let at = Point3::new(T::one(), T::from_f64(at_y), T::one());
            let roof = split_plane(at, n / n.norm(), tol);
            let SplitPart::Body(kept) = split(&body, &roof, tol).expect("the roof").below else {
                panic!("the roof leaves the sharp side")
            };
            body = kept;
        }
        body
    }

    /// The width named by `by` in ε, and how a row calls it.
    fn named(self, by: f64, tol: Tol) -> (f64, String) {
        (by * tol.eps(), format!("{self:?}, {by} eps wide"))
    }
}

/// The strips read over a box, and the widths, in ε, at which each one's
/// turn is read. A wall under `10ε` thick is not built.
/// [`Strip::Edge`] is not among them: over a box the split refuses it
/// before there is a section
/// (`work/splitdoor/a-boxed-split-just-past-a-sharp-curved-edge-ends-as-a-defect-at-its-crossing.md`).
const BOXED: &[(Strip, &[f64])] = &[
    (Strip::Corner, &[2.5, 5.0, 9.0, 12.0]),
    (Strip::Wall, &[12.0, 14.0]),
];
/// Those read at a point beside them.
const EDGE: &[(Strip, &[f64])] = &[(Strip::Edge, &[2.5, 5.0, 9.0, 12.0])];

fn sides<T: Decide + AtRestPolicy>(what: &str, got: SplitResult<T>) -> [T::Finished; 2] {
    [got.above, got.below].map(|part| match part {
        SplitPart::Body(body) => body,
        SplitPart::Empty => panic!("{what}: a side is empty"),
    })
}

/// A refusal for what is undecided of a piece: neither a defect of the
/// kernel, nor the section's own.
fn refuses_the_piece(what: &str, e: &SplitError) {
    let said = e.render(Reading::Build).to_string();
    assert!(!said.contains(KERNEL_DEFECT_ENDING), "{what}: {said}");
    assert!(said.starts_with("the piece on the"), "{what}: {said}");
}

fn a_section_is_measured<T: Decide + AtRestPolicy + Bounds>(strips: &[(Strip, &[f64])]) {
    let tol = Tol::witness();
    for &(strip, widths) in strips {
        for &by in widths {
            let (w, what) = strip.named(by, tol);
            let section = topo::plane_section(&strip.body::<T>(w, tol), &strip.plane(w, tol), tol)
                .unwrap_or_else(|e| panic!("{what}: {e}"));
            let [region] = &section.regions[..] else {
                panic!("{what}: {} regions", section.regions.len())
            };
            assert!(region.holes.is_empty(), "{what}");
            // The section is summed about its frame's origin, a metre off.
            let (area, off) = (strip.area(w, tol), 1.0e-15);
            let ends = region.area().ends().expect("the section's area certifies");
            assert!(
                ends.lo() < 1.01 * area + off && ends.hi() > 0.99 * area - off,
                "{what}: its area is {area:e}, and it reads {ends:?}"
            );
        }
    }
}

/// **A strip's section is measured wherever its turn is read.**
#[test]
fn a_strips_section_is_measured() {
    a_section_is_measured::<f64>(BOXED);
    a_section_is_measured::<f64>(EDGE);
}

#[test]
fn a_strips_section_is_measured_at_interval() {
    a_section_is_measured::<Interval>(BOXED);
}

/// The strips whose two pieces are finished bodies: a thinner one leaves a
/// piece two of whose faces or edges ε does not tell apart. A corner's piece
/// is a blade no thicker than the strip is wide, so under 10ε check 4 finds
/// that its faces nowhere part.
const BUILT: [(Strip, f64); 3] = [
    (Strip::Corner, 12.0),
    (Strip::Wall, 12.0),
    (Strip::Wall, 14.0),
];

fn a_split_is_followed<T: Decide + CertifiedPolicy + CertifiedBounds>(strips: &[(Strip, &[f64])]) {
    let tol = Tol::witness();
    for &(strip, widths) in strips {
        for &by in widths {
            let (w, what) = strip.named(by, tol);
            match split(&strip.body::<T>(w, tol), &strip.plane(w, tol), tol) {
                Ok(got) => {
                    for side in sides(&what, got) {
                        topo::validate_geometric(&side, tol)
                            .unwrap_or_else(|e| panic!("{what}: {e:?}"));
                    }
                }
                Err(e) => {
                    refuses_the_piece(&what, &e);
                    assert!(!BUILT.contains(&(strip, by)), "{what}: {e}");
                }
            }
        }
    }
}

/// **A strip is cut**: into two pieces that hold at rest, or into one that
/// is refused for its own faces and edges.
#[test]
fn a_strips_pieces_hold_at_rest() {
    a_split_is_followed::<f64>(BOXED);
    a_split_is_followed::<f64>(EDGE);
}

#[test]
fn a_strips_pieces_hold_at_rest_at_interval() {
    a_split_is_followed::<Interval>(BOXED);
}

/// Every op on the pair that builds has the operands' volume, and one that
/// refuses is no defect of the kernel. Answers whether all four built.
fn all_three(what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>, tol: Tol) -> bool {
    let oracle = VolumeOracle::new(a, b, tol);
    let mut built = true;
    for (op, x, y) in [
        (BooleanOp::Union, a, b),
        (BooleanOp::Intersect, a, b),
        (BooleanOp::Subtract, a, b),
        (BooleanOp::Subtract, b, a),
    ] {
        let what = format!("{what}, {op:?}");
        let got = match op {
            BooleanOp::Union => topo::union(x, y, tol),
            BooleanOp::Intersect => topo::intersect(x, y, tol),
            BooleanOp::Subtract => topo::subtract(x, y, tol),
        };
        match got {
            Ok(got) => oracle.assert(&what, op, x, y, got.body().map(|r| &*r.body)),
            Err(e) => {
                let said = e.to_string();
                assert!(!said.contains(KERNEL_DEFECT_ENDING), "{what}: {said}");
                built = false;
            }
        }
    }
    built
}

/// The pieces of `strip` at `by` ε, by volume and through the Booleans:
/// with each other, with a slab flush with the cut, and with a bar across
/// the strip.
fn pieces_hold(strip: Strip, by: f64) {
    let tol = Tol::witness();
    let (w, what) = strip.named(by, tol);
    let body = strip.body::<f64>(w, tol);
    let got = split(&body, &strip.plane(w, tol), tol).unwrap_or_else(|e| panic!("{what}: {e}"));
    let [above, below] = sides(&what, got);
    let volume = |b: &AtRestBody<f64>| topo::test_support::pinned_volume(&what, b, tol).volume;
    let (whole, parts) = (volume(&body), volume(&above) + volume(&below));
    assert!(
        (whole - parts).abs() < 1.0e-9 * whole,
        "{what}: {whole:e} into {parts:e}"
    );

    let block = |y, z| finished("a block", brick::<f64>((-3.0, 3.0), y, z, tol), tol);
    let slab = block((-3.0, 3.0), (0.3, strip.at(w)));
    let on_slab = all_three(&format!("{what}, on a slab"), &above, &slab, tol);
    let rejoined = all_three(&format!("{what}, the pieces"), &above, &below, tol);
    let (y, z) = match strip {
        Strip::Corner => ((0.5 - 20.0 * w, 0.5 + 20.0 * w), (0.3, 3.0)),
        Strip::Edge => ((-0.3 * w.sqrt(), 0.3 * w.sqrt()), (0.3, 3.0)),
        Strip::Wall => ((-1.0, 1.0), (0.2, 0.8)),
    };
    let bar = block(y, z);
    let above_barred = all_three(&format!("{what}, above and a bar"), &above, &bar, tol);
    let below_barred = all_three(&format!("{what}, below and a bar"), &below, &bar, tol);
    // Every strip of 12ε takes the flush pairs, and a wall the bar too.
    if by >= 12.0 {
        assert!(on_slab && rejoined, "{what}: a flush Boolean refuses");
        assert!(
            strip != Strip::Wall || above_barred && below_barred,
            "{what}: a bar across refuses"
        );
    }
}

#[test]
fn the_pieces_of_a_corner_12_eps_wide_hold() {
    pieces_hold(Strip::Corner, 12.0);
}

#[test]
fn the_pieces_of_a_wall_12_eps_thick_hold() {
    pieces_hold(Strip::Wall, 12.0);
}

#[test]
fn the_pieces_of_a_wall_14_eps_thick_hold() {
    pieces_hold(Strip::Wall, 14.0);
}

fn a_thin_strip_refuses<T: Decide + AtRestPolicy>(strips: &[Strip]) {
    let tol = Tol::witness();
    for &strip in strips {
        for by in [1.2, 1.5] {
            let (w, what) = strip.named(by, tol);
            let (body, plane) = (strip.body::<T>(w, tol), strip.plane(w, tol));
            let cut = split(&body, &plane, tol)
                .map(|_| ())
                .expect_err("the split read the turn");
            let SplitError::Finish(SplitFinishError::SectionWindingUndecided {
                unread: Some(by_split),
                ..
            }) = &cut
            else {
                panic!("{what}: {cut:?}")
            };
            let query = topo::plane_section(&body, &plane, tol)
                .map(|_| ())
                .expect_err("the section query read the turn");
            let SectionError::WindingUndecided {
                unread: Some(by_query),
                ..
            } = &query
            else {
                panic!("{what}: {query:?}")
            };
            for unread in [by_split, by_query] {
                let LoopTurnWhy::Together([a, b]) = unread.why else {
                    panic!("{what}: {unread:?}")
                };
                assert_ne!(a, b, "{what}: two edges are named");
            }
            for said in [
                cut.render(Reading::Build).to_string(),
                query.render(Reading::Build).to_string(),
            ] {
                assert!(
                    said.starts_with("which way a loop of a face turns"),
                    "{what}: {said}"
                );
                assert!(said.contains("Recourse: "), "{what}: {said}");
                assert!(!said.contains(KERNEL_DEFECT_ENDING), "{what}: {said}");
            }
        }
    }
}

/// **A strip too thin to read is refused by the split and by the section
/// query**, each naming two distinct edges of the cut and what helps,
/// and neither as a defect of the kernel.
#[test]
fn a_strip_too_thin_to_read_refuses_with_the_readers_reason() {
    a_thin_strip_refuses::<f64>(&[Strip::Corner, Strip::Edge]);
}

#[test]
fn a_strip_too_thin_to_read_refuses_with_the_readers_reason_at_interval() {
    a_thin_strip_refuses::<Interval>(&[Strip::Corner]);
}

/// **A tip too small for its volume's sign to be read says to move the
/// plane**, and moving it does cut: half a rod, cut across the corner of
/// its flat side `by`ε in, so that the section is a few ε all round.
#[test]
fn a_tip_too_small_to_read_says_to_move_the_plane() {
    let tol = Tol::witness();
    let half = vec![(Point2::new(1.0, 0.0), 1.0), (Point2::new(-1.0, 0.0), 0.0)];
    let rod = finished("half a rod", prism(half, 1.0, tol), tol);
    let n = Vec3::new(1.0, -1.0, 1.0) / 3.0_f64.sqrt();
    let cut = |by: f64| {
        let at = Point3::new(1.0, 0.0, 1.0) - n * (by * tol.eps());
        split(&rod, &split_plane(at, n, tol), tol)
    };
    match cut(10.5) {
        Err(e) => {
            let said = e.render(Reading::Build).to_string();
            assert!(
                said.contains("the sign of a solid's volume cannot be read")
                    && said.ends_with("Recourse: move the split plane so that the piece is larger"),
                "{said}"
            );
        }
        Ok(_) => panic!("the tip's volume was read"),
    }
    let far = cut(1.0e-2 / tol.eps()).expect("a tip a centimetre deep");
    assert!(matches!(
        (&far.above, &far.below),
        (SplitPart::Body(_), SplitPart::Body(_))
    ));
}
