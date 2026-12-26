//! **A line records its director and its signed length together**
//! (`profile::Stride`), minted so that its start plus its length along
//! its director is its end as a formula. Read at the symbolic scalar
//! inside a session, where a form is a node and a formula's identity is
//! a proof:
//!
//! - a side a verb states by direction and length holds the length node
//!   it was handed, constructed and validated alike: no root on the way
//!   (red when the verb records no stride and the chord's is minted, or
//!   when the straight leg reads its length back through a root);
//! - an axis side's minted stride and a stated sloped side's each reach
//!   their end as a form: `start + length·director − end` is proved zero
//!   in each component (red when the axis's length is the chord's norm,
//!   `√(x²)`, or loses the sense that signs its axis).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::sym::with_session_rules;
use geom_core::{
    Decide, Expression, Interval, ParamSymbol, Point2, Real, Sym, SymBudget, SymRules, Tol,
};
use profile::{
    ConstructedLoop, ConstructedProfile, ConstructedSegment, Open, Profile, SegmentKind,
    SketchPlane, Start, Stride, ValidatedProfile, test_support::bulge_loop,
};

type Lane = Sym<Interval>;

fn tol() -> Tol {
    Tol::witness()
}

fn in_session<R>(f: impl FnOnce() -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, SymRules::shipped(), f).0
}

/// The parameter `name` over `c ± eps/64`, a box validation decides.
fn param(name: &str, c: f64) -> Lane {
    let h = tol().eps() / 64.0;
    Sym::param(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(c - h, c + h),
    )
}

fn lit(x: f64) -> Lane {
    Lane::from_f64(x)
}

fn validated<T: Decide>(loops: Vec<ConstructedLoop<T>>) -> ValidatedProfile<T> {
    ConstructedProfile::new(SketchPlane::xy(), loops)
        .validate(tol())
        .expect("the profile validates")
}

/// A constructed line's recorded stride.
fn recorded<T: Real>(s: ConstructedSegment<T>) -> Stride<T> {
    match s {
        ConstructedSegment::Line { stride } => stride,
        other => panic!("a line that records its stride: {other:?}"),
    }
}

/// A validated line's stride.
fn stride<T: Real>(k: SegmentKind<T>) -> Stride<T> {
    match k {
        SegmentKind::Line { stride } => stride,
        SegmentKind::Arc { .. } => panic!("a line"),
        SegmentKind::Ellipse { .. } => profile::test_support::no_ellipse_arc(),
    }
}

/// `x` proved zero as a form.
fn proved_zero(x: Lane) -> bool {
    x.expression().and_then(Expression::proves_zero).is_some()
}

/// **Each verb that states a side by direction and length records the
/// length node it was handed**: the directed leg (`toward` then
/// `line`), the straight continuation off it (`line` again), and the
/// rectangle's four sides (its width and height). The validated loop
/// carries each, so a door reads the authored node.
#[test]
fn a_stated_side_holds_the_length_it_was_given() {
    in_session(|| {
        let (first, more) = (param("first", 1.5), param("more", 0.5));
        let lp = Open
            .at(Point2::new(param("x0", 0.25), lit(0.0)))
            .toward(lit(3.0), lit(4.0), tol())
            .unwrap()
            .line(first, tol())
            .unwrap()
            .tangent()
            .line(more, tol())
            .unwrap()
            .line_to(Point2::new(lit(3.0), lit(0.0)), tol())
            .unwrap()
            .line_to(Start, tol())
            .unwrap()
            .loop_;
        let segs = lp.segments();
        for (k, given, what) in [
            (0, first, "the directed leg"),
            (1, more, "the continuation"),
        ] {
            let rec = recorded(segs[k]);
            assert_eq!(
                rec.length().node(),
                given.node(),
                "{what} records the length node it was handed: {:?}",
                rec.length()
            );
        }
        // The loop winds clockwise, so validation retraces it: the two
        // stated sides are other canonical sides, their directors
        // negated and their lengths kept.
        let vp = validated(vec![lp]);
        let sides = vp.regions()[0].outer().segments();
        for (given, what) in [(first, "the directed leg"), (more, "the continuation")] {
            assert!(
                sides
                    .iter()
                    .any(|s| matches!(s.kind, SegmentKind::Line { stride } if stride.length().node() == given.node())),
                "validation carries {what}'s stated length node"
            );
        }

        let (w, h) = (param("w", 2.0), param("h", 1.0));
        let rect = profile::rectangle(Point2::new(param("cx", 1.0), lit(0.0)), w, h, tol())
            .unwrap()
            .loop_;
        let vp = validated(vec![rect.clone()]);
        for (k, given) in [(0, w), (1, h), (2, w), (3, h)] {
            assert_eq!(
                recorded(rect.segments()[k]).length().node(),
                given.node(),
                "rectangle side {k} records its authored extent"
            );
            assert_eq!(
                stride(vp.regions()[0].outer().segments()[k].kind)
                    .length()
                    .node(),
                given.node(),
                "rectangle side {k}: validation carries it"
            );
        }
    });
}

/// **A stride reaches its end as a form**, for a side along an axis
/// and for a sloped one: `start + length·director − end`, each
/// component proved zero. The axis side is a table's `(W, 1) → (0, 1)`,
/// whose `y` difference `1 − 1` is a literal zero, so validation mints
/// the sensed axis `−x̂` and the length `−(0 − W)`; the rectangle's top
/// side runs the same way from the verb. The sloped side is the
/// directed leg at `(3, 4)`.
#[test]
fn a_stride_reaches_its_end_as_a_form() {
    in_session(|| {
        let w = param("w", 1.0);
        let z = lit(0.0);
        let table = bulge_loop(vec![
            (Point2::new(z, z), z),
            (Point2::new(w, z), z),
            (Point2::new(w, lit(1.0)), z),
            (Point2::new(z, lit(1.0)), z),
        ]);
        let vp = Profile::new(SketchPlane::xy(), vec![table])
            .validate(tol())
            .expect("the table validates");
        let rect = profile::rectangle(Point2::new(param("cx", 1.0), z), w, lit(1.0), tol())
            .unwrap()
            .loop_;
        let sloped = Open
            .at(Point2::new(param("x0", 0.25), z))
            .toward(lit(3.0), lit(4.0), tol())
            .unwrap()
            .line(param("len", 1.5), tol())
            .unwrap()
            .line_to(Point2::new(lit(3.0), z), tol())
            .unwrap()
            .line_to(Start, tol())
            .unwrap()
            .loop_;
        let rect = validated(vec![rect]);
        let sloped = validated(vec![sloped]);
        for (what, vp, k) in [
            ("the table's axis side minted at validation", &vp, 2),
            ("the rectangle's top side", &rect, 2),
            ("the directed sloped leg", &sloped, 0),
        ] {
            let side = vp.regions()[0].outer().segments()[k];
            let s = stride(side.kind);
            let reached = s.end_from(side.start);
            for (axis, miss) in [("x", reached.x - side.end.x), ("y", reached.y - side.end.y)] {
                assert!(
                    proved_zero(miss),
                    "{what}: start + length·director is the end in {axis} as a form: {s:?}"
                );
            }
        }
    });
}

/// **A stride handed to validation is kept, not minted again**: a hop's
/// (`line_to` between a leg end and a point carrying a parameter, so its
/// chord is the quotient over a box) and a stated leg's reach the
/// validated loop as the same nodes, director and length; and every
/// validated line holds one (the type's: `SegmentKind::Line`'s stride
/// is no `Option`). Red when validation mints every line again from its
/// chord (`seg::validated_kind` ignoring what was stored): the hop's
/// length would be a second read of the same chord, a new node.
#[test]
fn a_stride_handed_to_validation_is_kept() {
    in_session(|| {
        let t = param("t", 1.5);
        let lp = Open
            .at(Point2::new(lit(0.0), lit(0.0)))
            .toward(lit(1.0), lit(0.0), tol())
            .unwrap()
            .line(lit(2.0), tol())
            .unwrap()
            .line_to(Point2::new(t, lit(1.0)), tol())
            .unwrap()
            .line_to(Start, tol())
            .unwrap()
            .loop_;
        let handed: Vec<Stride<Lane>> = lp.segments().iter().map(|&s| recorded(s)).collect();
        let vp = validated(vec![lp]);
        let kept: Vec<Stride<Lane>> = vp.regions()[0]
            .outer()
            .segments()
            .iter()
            .map(|s| stride(s.kind))
            .collect();
        for (k, h) in handed.iter().enumerate() {
            assert!(
                kept.iter().any(|v| v.length().node() == h.length().node()
                    && v.director().get().x.node() == h.director().get().x.node()
                    && v.director().get().y.node() == h.director().get().y.node()),
                "segment {k}: validation keeps the stride it was handed, node for node: \
                 {h:?} among {kept:?}"
            );
        }
    });
}
