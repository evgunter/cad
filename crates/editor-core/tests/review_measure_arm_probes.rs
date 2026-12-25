//! Review probes of the measure read over the ball that holds both faces:
//! where the derivative is read, and what moves it and the verdict.
//! Four rows are red at the head they were written against, and say so.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, ang, len};
use editor_core::test_support::{AnyEvaluate, evaluate_any};
use editor_core::{
    CancelToken, CapEnd, Coord, Dimension, DocEdit, DocumentId, EvalOptions, Evaluation, Formula,
    FreeVar, LoopProgram, MeasurePrimitive, Node, ProfileDoc, ProfileProgram, ProgramStep,
    ProgramTarget, RecipeNodeId, SitedRef, TargetAxis, UnitSym, VarName, apply,
};
use geom_core::{Dual64, Tol};

const LEAN: &str = "lean";
const THICK: f64 = 0.01;
const APART: f64 = 0.005;

fn insert(doc: &ProfileDoc, edit: DocEdit<ProfileProgram>) -> ProfileDoc {
    apply(doc, &edit, Tol::witness())
        .unwrap_or_else(|e| panic!("edit refused: {e}"))
        .doc
}

fn polygon(pts: &[(f64, f64)]) -> LoopProgram<Formula> {
    let at = |&(x, y): &(f64, f64)| [len(x), len(y)];
    let mut steps = vec![ProgramStep::At(at(&pts[0]))];
    steps.extend(
        pts[1..]
            .iter()
            .map(|p| ProgramStep::LineTo(ProgramTarget::Point(at(p)))),
    );
    steps.push(ProgramStep::LineTo(ProgramTarget::Start));
    LoopProgram::Chain(steps)
}

fn disc(x: f64, y: f64, r: f64) -> LoopProgram<Formula> {
    LoopProgram::Circle {
        centre: [len(x), len(y)],
        radius: len(r),
    }
}

fn square(x: f64, y: f64, half: f64) -> LoopProgram<Formula> {
    polygon(&[
        (x - half, y - half),
        (x + half, y - half),
        (x + half, y + half),
        (x - half, y + half),
    ])
}

fn plate(doc: ProfileDoc, outline: LoopProgram<Formula>) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![outline],
            ids: Vec::new(),
            on: None,
        }),
    );
    fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(THICK),
            slide: editor_core::straight(),
        },
    )
}

fn cap(ev: &Evaluation<f64>, node: RecipeNodeId, end: CapEnd) -> SitedRef {
    use editor_core::{EntityKind, NamePat, SegPat, SegTag, Selector, select};
    let own = NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Cap).side(end));
    let mut found = select(ev, node, &Selector::of(own));
    assert_eq!(found.len(), 1, "one {end:?} cap");
    SitedRef::new(node, found.remove(0))
}

fn run<T: AnyEvaluate>(doc: &ProfileDoc, o: &EvalOptions) -> Evaluation<T> {
    evaluate_any::<T>(doc, None, &CancelToken::new(), o, Tol::witness())
}

/// Two plates face to face, `APART` between them, the upper turned by the
/// variable `lean` about the y axis through its sketch's origin and slid to
/// `at`.
fn facing(
    lower: LoopProgram<Formula>,
    upper: LoopProgram<Formula>,
    at: (f64, f64),
    lean: f64,
    primitive: MeasurePrimitive<u32>,
) -> (ProfileDoc, editor_core::VarId) {
    let doc = ProfileDoc::empty(DocumentId::derive("review-measure-arm"), Tol::witness());
    let doc = insert(
        &doc,
        DocEdit::DeclareVar {
            name: VarName::from_static(LEAN),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Angle,
                value: lean,
                display_unit: UnitSym::canonical_for(Dimension::Angle),
                distribution: None,
            }),
        },
    );
    let (doc, a) = plate(doc, lower);
    let (doc, b) = plate(doc, upper);
    let (doc, a) = fixture::in_world(doc, a, &editor_core::Frame::IDENTITY);
    let (doc, b) = fixture::in_world_by(
        doc,
        b,
        vec![
            (Coord::Spin(Some(TargetAxis::X)), ang(0.0)),
            (
                Coord::Spin(Some(TargetAxis::Y)),
                Formula::named(VarName::from_static(LEAN), Dimension::Angle),
            ),
            (Coord::Spin(Some(TargetAxis::Z)), ang(0.0)),
            (Coord::slide(TargetAxis::X), len(at.0)),
            (Coord::slide(TargetAxis::Y), len(at.1)),
            (Coord::slide(TargetAxis::Z), len(THICK + APART)),
        ],
    );
    let ev = run::<f64>(&doc, &EvalOptions::default());
    let refs = vec![cap(&ev, a, CapEnd::End), cap(&ev, b, CapEnd::Start)];
    let (doc, m) = fixture::measure_node(&doc, primitive, refs);
    let var = fixture::output(&doc, m);
    (doc, var)
}

/// A disc of radius `r`, bored to `bore` (0 for none), against a square
/// plate leaning by `lean` about the disc's middle: the disc turned about
/// its axis, or extruded.
fn washer(
    r: f64,
    bore: f64,
    turned: bool,
    half: f64,
    lean: f64,
) -> Option<(ProfileDoc, editor_core::VarId)> {
    use core::f64::consts::{FRAC_PI_2, TAU};
    let doc = ProfileDoc::empty(DocumentId::derive("review-measure-washer"), Tol::witness());
    let doc = insert(
        &doc,
        DocEdit::DeclareVar {
            name: VarName::from_static(LEAN),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Angle,
                value: lean,
                display_unit: UnitSym::canonical_for(Dimension::Angle),
                distribution: None,
            }),
        },
    );
    let loops = if turned {
        vec![polygon(&[(bore, 0.0), (r, 0.0), (r, THICK), (bore, THICK)])]
    } else if bore > 0.0 {
        vec![disc(0., 0., r), disc(0., 0., bore)]
    } else {
        vec![disc(0., 0., r)]
    };
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, a) = if turned {
        fixture::insert(
            doc,
            fixture::revolve_about(profile, (0., 0.), ang(FRAC_PI_2), ang(TAU)),
        )
    } else {
        fixture::insert(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(THICK),
                slide: editor_core::straight(),
            },
        )
    };
    let (doc, b) = plate(doc, square(0., 0., half));
    // Turned about its own y, the disc is stood up along the world's z.
    let stand = if turned { ang(FRAC_PI_2) } else { ang(0.0) };
    let (doc, a) = fixture::in_world_by(
        doc,
        a,
        fixture::turned_to([0.; 3], &[(TargetAxis::X, stand)]),
    );
    let lean = Formula::named(VarName::from_static(LEAN), Dimension::Angle);
    let (doc, b) = fixture::in_world_by(
        doc,
        b,
        fixture::turned_to([0., 0., THICK + APART], &[(TargetAxis::Y, lean)]),
    );
    let ev = run::<f64>(&doc, &EvalOptions::default());
    let under = cap(&ev, b, CapEnd::Start);
    let planes = {
        use editor_core::{EntityKind, GeomPred, NamePat, Selector, SurfaceKindSet, select_where};
        select_where(
            &ev,
            a,
            &Selector::of(NamePat::of_kind(EntityKind::Face)),
            &[GeomPred::SurfaceKind(SurfaceKindSet::just(
                geom::SurfaceKind::Plane,
            ))],
            &ProfileDoc::empty_derived("review-noparams", Tol::witness()).var_env::<f64>(),
            Tol::witness(),
        )
        .unwrap()
    };
    // The face that stands `APART` from the plate, and not a thickness more.
    planes.into_iter().find_map(|name| {
        let refs = vec![SitedRef::new(a, name), under.clone()];
        let (doc, m) = fixture::measure_node(&doc, GAP, refs);
        let m = fixture::output(&doc, m);
        let ev = run::<f64>(&doc, &EvalOptions::default());
        let at = fixture::reading(&doc, &ev, m)?;
        ((at.abs() - APART).abs() < 1e-6).then_some((doc, m))
    })
}

/// **One disc has one sensitivity to a lean about its middle**, turned or
/// extruded. Red at the head reviewed: 0 extruded, -25 mm/rad turned, whose
/// face's one corner is its seam.
#[test]
fn a_discs_sensitivity_is_the_same_turned_or_extruded() {
    let of = |turned| {
        let (doc, m) = washer(0.05, 0.0, turned, 0.05, 0.0).expect("the gap reads");
        seeded(&doc, m).expect("the seeded gap reads").deriv
    };
    let (extruded, turned) = (of(false), of(true));
    assert!(
        (extruded - turned).abs() < 1e-6,
        "{extruded} extruded, {turned} turned"
    );
}

/// **One disc has one verdict**, turned or extruded, at a lean of ten ε a
/// metre, half an ε over the disc. Red at the head reviewed: the turned one
/// refuses.
#[test]
fn a_discs_verdict_is_the_same_turned_or_extruded() {
    let lean = 10.0 * Tol::witness().eps();
    let reads = |turned| washer(0.05, 0.0, turned, 0.05, lean).is_some();
    assert_eq!(reads(false), reads(true), "extruded, turned");
}

/// **A 100 mm turned flange over a 1 mm plate reads its gap** at a lean of
/// ten ε a metre. Reads before the measure was taken over the faces' ball;
/// red at the head reviewed.
#[test]
fn a_turned_flange_over_a_small_plate_reads() {
    let lean = 10.0 * Tol::witness().eps();
    assert!(washer(0.05, 0.0, true, 0.0005, lean).is_some());
}

const GAP: MeasurePrimitive<u32> = MeasurePrimitive::Gap { outer: 0, inner: 1 };

fn seeded(doc: &ProfileDoc, m: editor_core::VarId) -> Option<Dual64> {
    let o = EvalOptions {
        seeding: editor_core::Seeding::one(doc.var_named(LEAN).unwrap()),
        ..EvalOptions::default()
    };
    fixture::reading(doc, &run::<Dual64>(doc, &o), m)
}

/// **A 0.1 mm chamfer on one corner of a 100 mm plate moves its
/// sensitivity to a lean by about the chamfer.** Red at the head reviewed:
/// 0 without it, -4.99 mm/rad with it, since the corner counts twice.
#[test]
fn a_small_chamfer_moves_a_sensitivity_by_its_size() {
    let (h, c) = (0.05, 1e-4);
    let chamfered = polygon(&[(-h, -h), (h, -h), (h, h - c), (h - c, h), (-h, h)]);
    let of = |upper| {
        let (doc, m) = facing(square(0., 0., h), upper, (0., 0.), 0.0, GAP);
        seeded(&doc, m).expect("the seeded gap reads").deriv
    };
    let (sharp, broken) = (of(square(0., 0., h)), of(chamfered));
    assert!(
        (sharp - broken).abs() < 2.0 * c,
        "{sharp} sharp, {broken} chamfered"
    );
}
