//! **What a reading of a gathered cone leaves on the record**
//! ([`Cone::reads_tied`]): of a cone at one vertex, its answer, whichever
//! parity reference gave it; of a cone of several, each step; and an
//! escalation where no reference reads.

#![allow(clippy::expect_used, clippy::panic)]

use super::{Cone, ConeReading, Dir, Fan, LinkRead, Material, Unread, Unsettled};
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{
    Band, Decide, Interval, ParamSymbol, Point3, Predicate, Sign, Sym, SymBudget, Tol,
};

type Said = Vec<(Predicate, Sign)>;

/// The corner about `p` of the rays to `far`, and the direction to `at`
/// ([`corners`]).
fn corner<T: Decide>(
    p: Point3<T>,
    far: [Point3<T>; 3],
    at: Point3<T>,
) -> (Cone<T, Dir<T>>, Dir<T>) {
    corners(p, &[far], at)
}

/// Corners of three faces about `p`, one for each of `fars`: its faces
/// bounded in turn by the rays from `p` to its three points, its material on
/// the side of their mean; and the direction from `p` to `at`.
fn corners<T: Decide>(
    p: Point3<T>,
    fars: &[[Point3<T>; 3]],
    at: Point3<T>,
) -> (Cone<T, Dir<T>>, Dir<T>) {
    let ray = |q: Point3<T>| super::point_ray(p, q);
    let face = |a: Point3<T>, b: Point3<T>| Fan {
        outward: (b - p).cross(a - p).normalize(),
        apex: p,
        rays: vec![ray(b), ray(a)],
    };
    let fans: Vec<_> = fars
        .iter()
        .flat_map(|&[a, b, c]| [face(b, c), face(c, a), face(a, b)])
        .collect();
    let cone = Cone::gathered(p, fans, Vec::new()).expect("a cone of faces");
    (cone, ray(at))
}

/// `[x, y, z]` at the scalar a row reads at.
fn point<T: Decide>([x, y, z]: [f64; 3]) -> Point3<T> {
    let c = geom_core::test_support::fixture::<T>;
    Point3::new(c(x), c(y), c(z))
}

/// `read` at the parameter over `±half`.
fn over<R>(symbol: &str, half: f64, read: impl FnOnce(Sym<Interval>) -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let symbol = ParamSymbol::new(test_utils::symbol_id(symbol));
    let (read, _) = geom_core::sym::with_session(budget, || {
        let boxed = Interval::from_bounds(-half, half);
        read(Sym::param_over(symbol, boxed, -half, half))
    });
    read
}

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness band")
}

fn logged<R>(read: impl FnOnce() -> R) -> (R, Recorded) {
    let bracket = Bracket::open();
    let read = read();
    (read, bracket.finish())
}

fn said(log: &Recorded) -> Said {
    log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect()
}

/// **A leaf reads by other steps than its member, and records what it
/// does.** One edge of a corner leans with the box: over the box the crossing
/// of an arc is placed nowhere on it, where the member's is placed, so the
/// leaf reads other sides than the member. Each leaves the one answer. Red
/// where an arc's clearance, a side or a wedge stays on the record. A cone of
/// several vertices leaves each of those, so that such a leaf parts. The
/// second pose is the first's complement.
#[test]
fn a_direction_is_recorded_once_whichever_steps_answer() {
    fn read<T: Decide>(t: T, reflex: bool) -> (Option<Material>, Said, Said) {
        let c = geom_core::test_support::fixture::<T>;
        let leaning = Point3::new(
            c(1.5) * t - c(2.0),
            c(-0.5) * t - c(2.0),
            c(0.25) - c(0.5) * t,
        );
        let [one, two] = [[1.0, 0.0, -2.0], [-0.5, -0.5, 0.5]].map(point);
        let far = if reflex {
            [two, one, leaning]
        } else {
            [two, leaning, one]
        };
        let (cone, at) = corner(Point3::origin(), far, point([0.0, 1.5, -0.5]));
        let rd = ConeReading::ByApexes(band());
        let (_, steps) = logged(|| cone.reads_given(at, &[], rd));
        let (got, log) = logged(|| cone.material_tied(at, &[], band()));
        assert!(log.escalations.is_empty(), "{:?}", log.escalations);
        let several = cone.of_several(true);
        let (same, kept) = logged(|| several.material_tied(at, &[], band()));
        assert_eq!(
            (same.ok(), said(&kept)),
            (got.as_ref().ok().copied(), said(&steps))
        );
        (got.ok(), said(&steps), said(&log))
    }
    for (reflex, material, sign) in [
        (false, Material::Out, Sign::Positive),
        (true, Material::In, Sign::Negative),
    ] {
        let (got, near, member) = read(0.0_f64, reflex);
        let (boxed, passed, leaf) = over("on_record_corner", 0.1, |t| read(t, reflex));
        assert_eq!((got, boxed), (Some(material), Some(material)));
        assert_ne!(near, passed, "the premise: {material:?} by other steps");
        assert_eq!(member, vec![(LinkRead::Material.erased(), sign)]);
        assert_eq!(leaf, member, "{material:?}");
    }
}

/// **The record names the sheet a direction lies on**, and tells it from an
/// edge of the material. The octant's three faces and its three edges, read
/// whole and for the side alone, which says no more than that they are on
/// the boundary. Red where two sheets leave one record, or where the side's
/// reader is told a sheet.
#[test]
fn a_direction_on_the_boundary_says_which_sheet() {
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let (material, along, sheet) = (
        LinkRead::Material.erased(),
        LinkRead::Along.erased(),
        LinkRead::Sheet.erased(),
    );
    let read = |at: [f64; 3]| {
        let (cone, at) = corner::<f64>(Point3::origin(), axes.map(point), point(at));
        let (whole, log) = logged(|| cone.material_tied(at, &[], band()));
        let (side, alone) = logged(|| cone.side_tied(at, &[], band()));
        assert_eq!(side.ok(), Some(Sign::Zero));
        assert_eq!(said(&alone), vec![(material, Sign::Zero)]);
        (whole.expect("on the boundary"), said(&log))
    };
    // The faces in the cone's order: opposite the first ray, the second and
    // the third.
    for (k, at) in [[0.0, 1.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 0.0]]
        .into_iter()
        .enumerate()
    {
        let mut names = vec![(material, Sign::Zero), (along, Sign::Zero)];
        names.extend((0..k).map(|_| (sheet, Sign::Zero)));
        names.push((sheet, Sign::Positive));
        assert_eq!(read(at), (Material::On(k), names));
    }
    for at in axes {
        let names = vec![(material, Sign::Zero), (along, Sign::Positive)];
        assert_eq!(read(at), (Material::Boundary, names));
    }
}

/// **A box no reference reads over is split, and does not part.** An octant
/// one of whose edges leans with the box: over the whole box an enclosure places no arc's crossing, on no margin,
/// where every member reads the direction outside. The question leaves one
/// escalation, which a narrower box may decide, and one does. Red where it
/// leaves nothing: the leaf then differs from its witness for good.
#[test]
fn a_box_no_reference_reads_over_escalates_and_a_narrower_one_reads() {
    fn read<T: Decide>(t: T) -> (bool, Option<Sign>, Recorded) {
        let c = geom_core::test_support::fixture::<T>;
        let leaning = Point3::new(c(0.5) - t, c(1.0), c(0.0));
        let far = [point([1.0, 0.0, 0.0]), leaning, point([0.0, 0.0, 1.0])];
        let (cone, at) = corner(Point3::origin(), far, point([0.0, 0.0, -1.0]));
        let unplaced = matches!(
            cone.reads_given(at, &[], ConeReading::ByApexes(band())),
            Err(Unread::Arc {
                why: Unsettled::Unplaced,
                ..
            })
        );
        let (side, log) = logged(|| cone.side_tied(at, &[], band()));
        (unplaced, side.ok(), log)
    }
    let outside = vec![(LinkRead::Material.erased(), Sign::Positive)];
    for t in [-0.3, 0.0, 0.3] {
        let (_, side, log) = read(t);
        assert_eq!((side, said(&log)), (Some(Sign::Positive), outside.clone()));
    }
    let (unplaced, side, log) = over("on_record_lean", 0.3, read);
    assert!(unplaced, "the premise: no margin refuses");
    assert_eq!((side, said(&log)), (None, Vec::new()));
    let [left] = &log.escalations[..] else {
        panic!("one escalation: {:?}", log.escalations);
    };
    assert_eq!(left.predicate(), LinkRead::Material.erased());
    assert!(!left.source.terminal_sliver, "a split may decide it");
    let (_, side, log) = over("on_record_lean", 0.05, read);
    assert_eq!((side, said(&log)), (Some(Sign::Positive), outside));
    assert!(log.escalations.is_empty(), "{:?}", log.escalations);
}

/// **Where references disagree, a box that answers by another than its
/// witness parts from it.** Two corners that share material, which one
/// embedded solid's do not: outside them both a direction reads inside by
/// some references and outside by others. The members read it by the first.
/// The box loses that one, reads another, and its sign has turned. Red where
/// the record does not tell the two.
#[test]
fn a_box_of_a_cone_whose_references_disagree_turns_the_recorded_sign() {
    fn read<T: Decide>(t: T) -> (Vec<Material>, Option<Sign>, Recorded) {
        let c = geom_core::test_support::fixture::<T>;
        let leaning = Point3::new(c(0.25), c(1.5) * t - c(0.5), c(1.5) + c(0.25) * t);
        let first = [point([-2.0, -0.5, 0.0]), leaning, point([0.5, 1.0, 0.0])];
        let other = [[0.0, 1.5, 2.0], [-2.0, 0.25, 2.0], [1.0, 0.25, 1.0]].map(point);
        let (cone, at) = corners(Point3::origin(), &[first, other], point([-1.0, 0.0, -1.0]));
        let each = cone.by_each_reference(at, &[], band());
        let (side, log) = logged(|| cone.side_tied(at, &[], band()));
        (each, side.ok(), log)
    }
    let record = |sign| vec![(LinkRead::Material.erased(), sign)];
    for t in [-0.1, 0.0, 0.1] {
        let (each, side, log) = read(t);
        assert!(
            each.contains(&Material::In) && each.contains(&Material::Out),
            "the premise: {each:?}"
        );
        assert_eq!(
            (side, said(&log)),
            (Some(Sign::Negative), record(Sign::Negative))
        );
    }
    let (_, side, log) = over("on_record_shared", 0.1, read);
    assert_eq!(
        (side, said(&log)),
        (Some(Sign::Positive), record(Sign::Positive))
    );
}

/// **Corners that share less than the band read one class by every
/// reference**, and so does a box of them. Two corners stand either side of
/// one plane, the second past it by a share of ε at its rays' reach, as an
/// embedded solid's may be. Its free edge leans with the box. The last depth
/// is the control: at 30 ε, past the band where no embedded solid's may be, they
/// disagree.
#[test]
fn corners_that_share_less_than_the_band_read_one_class_by_every_reference() {
    fn posed<T: Decide>(t: T, depth: f64, at: [f64; 3]) -> (Cone<T, Dir<T>>, Dir<T>) {
        let c = geom_core::test_support::fixture::<T>;
        let past = c(depth * band().zero());
        let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(point);
        let other = [
            Point3::new(past, c(1.0), c(0.25)),
            Point3::new(c(-1.0), t, c(0.0)),
            Point3::new(past, c(0.25), c(1.0)),
        ];
        corners(Point3::origin(), &[axes, other], point(at))
    }
    fn read<T: Decide>(t: T, depth: f64, at: [f64; 3]) -> (Option<Sign>, Recorded) {
        let (cone, at) = posed(t, depth, at);
        let (side, log) = logged(|| cone.side_tied(at, &[], band()));
        (side.ok(), log)
    }
    let ends = [-1.0, 1.0];
    let directions: Vec<[f64; 3]> = [0.0, 1.0]
        .into_iter()
        .flat_map(|x| ends.map(|y| (x, y)))
        .flat_map(|(x, y)| ends.map(|z| [x, y, z]))
        .collect();
    let agree = |depth: f64| {
        directions.iter().all(|&at| {
            let (side, _) = read(0.0_f64, depth, at);
            let (cone, at) = posed(0.0_f64, depth, at);
            let each = cone.by_each_reference(at, &[], band());
            each.iter().all(|m| Some(m.side()) == side)
        })
    };
    for depth in [-3.0, 0.95, 3.0] {
        assert!(agree(depth), "{depth} ε");
        let at = [0.0, -1.0, 1.0];
        let (member, _) = read(0.0_f64, depth, at);
        assert_eq!(member, Some(Sign::Positive), "{depth} ε: outside both");
        let (side, log) = over("on_record_shares", 0.2, |t| read(t, depth, at));
        assert!(
            log.escalations.is_empty(),
            "{depth} ε: {:?}",
            log.escalations
        );
        assert_eq!(side, member, "{depth} ε: a box of them");
    }
    assert!(!agree(30.0), "the control: past the band they disagree");
}

/// **A reference in band stays beside the answer of the one after it.** The
/// arc from the first reference to the direction passes a bound of the
/// material by a share of the band, and the second's passes it clear. The
/// record holds the answer and the one escalation, so a box that read so
/// would split. Red where the question drops what it passed over.
#[test]
fn a_reference_in_band_is_left_beside_the_answer() {
    let far = [[1.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 3.0]];
    // The first sector's centroid, and a point of the band beside the ray x̂,
    // the middle of the arc.
    let first = [0.0, 2.0, 3.0].map(|x: f64| x / 13.0_f64.sqrt());
    let beside = [1.0, 4.0 * band().zero(), 0.0];
    let at = [0, 1, 2].map(|i| 2.0 * beside[i] - first[i]);
    let (cone, at) = corner::<f64>(Point3::origin(), far.map(point), point(at));
    let (side, log) = logged(|| cone.side_tied(at, &[], band()));
    assert_eq!(side.ok(), Some(Sign::Positive));
    assert_eq!(
        said(&log),
        vec![(LinkRead::Material.erased(), Sign::Positive)]
    );
    let [left] = &log.escalations[..] else {
        panic!("one escalation: {:?}", log.escalations);
    };
    assert_eq!(left.predicate(), LinkRead::Wedge.erased());
}
