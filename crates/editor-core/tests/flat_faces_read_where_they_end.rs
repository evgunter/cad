//! **Two flat faces' gap is the mean height of the inner face's points off
//! the outer one's plane, and reads only where they all stand at one height**
//! (ERROR-DESIGN E3).
//!
//! So neither the number, its rate nor the verdict turns on how the inner
//! face was made, on how its boundary is cut into edges, on where it was
//! drawn, or on how large the outer face is.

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
            loops: vec![outline.into()],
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

/// The one `end` cap of the prism `of`, read at `site`, a copy of it, which
/// carries the prism's own names.
fn cap(ev: &Evaluation<f64>, site: RecipeNodeId, of: RecipeNodeId, end: CapEnd) -> SitedRef {
    use editor_core::{EntityKind, NamePat, SegPat, SegTag, Selector};
    let own = NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Cap).side(end));
    let mut found = editor_core::test_support::selected(ev, of, &Selector::of(own));
    assert_eq!(found.len(), 1, "one {end:?} cap");
    SitedRef::new(site, found.remove(0))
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
    let doc = ProfileDoc::empty(DocumentId::derive("flat-faces-facing"), Tol::witness());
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
    let (doc, lower) = fixture::in_world(doc, a, &geom_core::RigidMotion::identity());
    let (doc, upper) = fixture::in_world_by(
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
    let refs = vec![
        cap(&ev, lower, a, CapEnd::End),
        cap(&ev, upper, b, CapEnd::Start),
    ];
    let (doc, m) = fixture::measure_node(&doc, primitive, refs);
    let var = fixture::output(&doc, m);
    (doc, var)
}

/// A disc of radius `r` and a square plate `half` to a side's middle,
/// `APART` from it and leaning by `lean` about the disc's middle: the disc
/// turned about its axis, or extruded, and the disc's face the inner one or
/// the outer. `None` where the gap does not read.
fn disc_and_plate(
    r: f64,
    turned: bool,
    half: f64,
    lean: f64,
    disc_inner: bool,
) -> Option<(ProfileDoc, editor_core::VarId)> {
    use core::f64::consts::{FRAC_PI_2, TAU};
    let doc = ProfileDoc::empty(DocumentId::derive("flat-faces-disc"), Tol::witness());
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
        vec![polygon(&[(0.0, 0.0), (r, 0.0), (r, THICK), (0.0, THICK)])]
    } else {
        vec![disc(0., 0., r)]
    };
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: loops.into_iter().map(Into::into).collect(),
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
    let (doc, disc) = fixture::in_world_by(
        doc,
        a,
        fixture::turned_to([0.; 3], &[(TargetAxis::X, stand)]),
    );
    let lean = Formula::named(VarName::from_static(LEAN), Dimension::Angle);
    let (doc, leant) = fixture::in_world_by(
        doc,
        b,
        fixture::turned_to([0., 0., THICK + APART], &[(TargetAxis::Y, lean)]),
    );
    let ev = run::<f64>(&doc, &EvalOptions::default());
    let under = cap(&ev, leant, b, CapEnd::Start);
    let planes = {
        use editor_core::{EntityKind, GeomPred, NamePat, Selector, SurfaceKindSet, select_where};
        select_where(
            &ev,
            a,
            &Selector::of(NamePat::of_kind(EntityKind::Face)),
            &[GeomPred::SurfaceKind(SurfaceKindSet::just(
                geom::SurfaceKind::Plane,
            ))],
            &ProfileDoc::empty_derived("flat-faces-noparams", Tol::witness()).var_env::<f64>(),
            Tol::witness(),
        )
        .unwrap()
    };
    // The disc's face that stands `APART` from the plate, and not a thickness more.
    planes.into_iter().find_map(|name| {
        let mut refs = vec![SitedRef::new(disc, name), under.clone()];
        if disc_inner {
            refs.reverse();
        }
        let (doc, m) = fixture::measure_node(&doc, GAP, refs);
        let m = fixture::output(&doc, m);
        let ev = run::<f64>(&doc, &EvalOptions::default());
        let at = fixture::reading(&doc, &ev, m)?;
        ((at.abs() - APART).abs() < 1e-6).then_some((doc, m))
    })
}

const GAP: MeasurePrimitive<u32> = MeasurePrimitive::Gap { outer: 0, inner: 1 };

fn seeded(doc: &ProfileDoc, m: editor_core::VarId) -> Option<Dual64> {
    let o = EvalOptions {
        seeding: editor_core::Seeding::one(doc.var_named(LEAN).unwrap()),
        ..EvalOptions::default()
    };
    fixture::reading(doc, &run::<Dual64>(doc, &o), m)
}

/// **One disc has one gap, one rate and one verdict**, turned about its
/// axis, where its face's one corner is its seam, or extruded.
#[test]
fn a_disc_reads_alike_turned_or_extruded() {
    let read = |turned| {
        let (doc, m) = disc_and_plate(0.05, turned, 0.05, 0.0, true).expect("the gap reads");
        seeded(&doc, m).expect("the seeded gap reads")
    };
    let (extruded, turned) = (read(false), read(true));
    assert!((extruded.value - turned.value).abs() < 1e-12);
    assert!(
        extruded.deriv.abs() < 1e-6 && turned.deriv.abs() < 1e-6,
        "{extruded:?} extruded, {turned:?} turned: the lean is about the middle"
    );
    // The disc is 0.1 m across: its heights spread by half of ε, and by 30.
    for (lean, reads) in [(5.0, true), (300.0, false)] {
        let lean = lean * Tol::witness().eps();
        for turned in [false, true] {
            let got = disc_and_plate(0.05, turned, 0.05, lean, true).is_some();
            assert_eq!(got, reads, "lean {lean}, turned {turned}");
        }
    }
}

/// **A large outer face costs a small inner one nothing**: a 100 mm flange,
/// turned or extruded, reads the 1 mm plate beside it at leans of 8 to 14 ε a
/// metre, and the plate does not read the flange past the band.
#[test]
fn a_flange_reads_a_small_plate_that_leans() {
    let eps = Tol::witness().eps();
    for lean in [8.0, 10.0, 14.0] {
        for turned in [false, true] {
            assert!(disc_and_plate(0.05, turned, 0.0005, lean * eps, false).is_some());
        }
    }
    assert!(disc_and_plate(0.05, true, 0.0005, 300.0 * eps, false).is_some());
    assert!(disc_and_plate(0.05, true, 0.0005, 300.0 * eps, true).is_none());
}

/// **The number is the mean over the face, and the verdict its spread**: a
/// right triangle that leans about the line through its square corner reads
/// a third of the way along its leg, up to a spread of ε over the leg, and is
/// not parallel past the band.
#[test]
fn a_triangle_reads_at_its_centroid_up_to_the_edge_of_its_spread() {
    let (eps, leg) = (Tol::witness().eps(), 0.3);
    let triangle = || polygon(&[(0.0, 0.0), (leg, 0.0), (0.0, leg)]);
    let gap = |spread: f64| {
        let (doc, m) = facing(square(0., 0., 0.5), triangle(), (0., 0.), spread / leg, GAP);
        fixture::reading(&doc, &run::<f64>(&doc, &EvalOptions::default()), m)
    };
    for spread in [-0.99 * eps, 0.99 * eps] {
        let read = gap(spread).expect("its heights are one to within ε");
        // Turned about y by `lean`, a point `x` along stands `x·lean` lower.
        assert!(
            (read - (APART - spread / 3.0)).abs() < 0.01 * eps,
            "{read} at a spread of {spread}"
        );
    }
    for spread in [3.0, 1.01 * Tol::witness().k()] {
        assert_eq!(gap(spread * eps), None, "a spread of {spread} ε");
    }
}

/// **A tilt is priced along the way the face leans**: a beam 2 m long and
/// 20 mm wide rolled about its length reads, where the same tilt along its
/// length does not.
#[test]
fn a_long_beam_rolled_about_its_length_reads() {
    let lean = 17.5 * Tol::witness().eps();
    let beam = |x: f64, y: f64| polygon(&[(-x, -y), (x, -y), (x, y), (-x, y)]);
    let reads = |beam| {
        let (doc, m) = facing(square(0., 0., 1.0), beam, (0., 0.), lean, GAP);
        fixture::reading(&doc, &run::<f64>(&doc, &EvalOptions::default()), m).is_some()
    };
    assert!(reads(beam(0.01, 1.0)), "rolled about its length");
    assert!(!reads(beam(1.0, 0.01)), "tipped along its length");
}

/// **Where a face was drawn moves nothing**: a 20 mm plate that leans by a
/// fifth of ε over itself reads the same gap drawn on its sketch's origin
/// and 1 m off it, and its rate is how far the lean's line stands off it.
#[test]
fn a_face_drawn_far_from_its_origin_reads_where_it_is() {
    let lean = 10.0 * Tol::witness().eps();
    for off in [0.0, 0.1, 1.0] {
        let (doc, m) = facing(
            square(0., 0., 0.05),
            square(off, 0., 0.01),
            (-off, 0.),
            lean,
            GAP,
        );
        let read = seeded(&doc, m).unwrap_or_else(|| panic!("drawn {off} m off"));
        assert!(
            (read.value - (APART - off * lean)).abs() < 1e-3 * Tol::witness().eps(),
            "drawn {off} m off: {read:?}"
        );
        assert!(
            (read.deriv + off).abs() < 1e-6,
            "drawn {off} m off: {read:?}"
        );
    }
}

/// The gap from a 10 mm wall drawn along a 3-4-5 slope to the cap of a 10 mm
/// block turned to face it across [`APART`], both drawn `drawn` along the
/// slope from their sketches' origin, the block turned `lean` past the slope.
fn cap_over_a_slope(drawn: f64, lean: f64) -> Option<f64> {
    const SIDE: f64 = 0.01;
    let ((ux, uy), (nx, ny)) = ((0.8, 0.6), (-0.6, 0.8));
    let along = |s: f64, n: f64| (s * ux + n * nx, s * uy + n * ny);
    let (x0, x1) = (drawn, drawn + SIDE);
    let doc = ProfileDoc::empty(DocumentId::derive("flat-faces-slope"), Tol::witness());
    // The slope's wall is the run from the second corner to the third.
    let corners = [
        along(x1, -SIDE),
        along(x1, 0.0),
        along(x0, 0.0),
        along(x0, -SIDE),
    ];
    let (doc, slope) = plate(doc, polygon(&corners));
    let wall = fixture::fname(slope, fixture::wall(&doc, slope, 1));
    let (doc, block) = plate(
        doc,
        polygon(&[(x0, 0.0), (x1, 0.0), (x1, SIDE), (x0, SIDE)]),
    );
    let (doc, lower) = fixture::in_world(doc, slope, &geom_core::RigidMotion::identity());
    // Stood up, its end cap looks along -y, and turned by the slope's angle
    // it looks at the wall. The lean is taken about the sketch's origin, so
    // the slide takes back what it lifts the cap by.
    let lifted = THICK + APART - (drawn + 0.5 * SIDE) * lean;
    let (doc, upper) = fixture::in_world_by(
        doc,
        block,
        vec![
            (
                Coord::Spin(Some(TargetAxis::X)),
                ang(core::f64::consts::FRAC_PI_2),
            ),
            (Coord::Spin(Some(TargetAxis::Y)), ang(0.0)),
            (Coord::Spin(Some(TargetAxis::Z)), ang(uy.atan2(ux) + lean)),
            (Coord::slide(TargetAxis::X), len(lifted * nx)),
            (Coord::slide(TargetAxis::Y), len(lifted * ny)),
            (Coord::slide(TargetAxis::Z), len(0.0)),
        ],
    );
    let end = cap(
        &run::<f64>(&doc, &EvalOptions::default()),
        upper,
        block,
        CapEnd::End,
    );
    let (doc, m) = fixture::measure_node(&doc, GAP, vec![SitedRef::new(lower, wall), end]);
    let m = fixture::output(&doc, m);
    fixture::reading(&doc, &run::<f64>(&doc, &EvalOptions::default()), m)
}

/// **Two faces at a slope no axis runs along are parallel at the faces**,
/// wherever their sketches' origins are: a cap that leans by a tenth of ε over
/// itself reads its 5 mm, and one that leans by 100 ε is not parallel.
#[test]
fn a_cap_is_read_against_a_slope_where_the_faces_are() {
    let eps = Tol::witness().eps();
    for drawn in [0.0, 0.1, 0.3, 1.0] {
        let gap = cap_over_a_slope(drawn, 10.0 * eps);
        let gap = gap.unwrap_or_else(|| panic!("drawn {drawn} m off"));
        assert!(
            (gap - APART).abs() < 0.2 * eps,
            "drawn {drawn} m off: {gap}"
        );
        assert_eq!(
            cap_over_a_slope(drawn, 1e4 * eps),
            None,
            "drawn {drawn} m off"
        );
    }
}

/// **`distance` of two flat faces is their gap without its sign.**
#[test]
fn a_distance_of_two_flat_faces_is_their_gap_unsigned() {
    let lean = 10.0 * Tol::witness().eps();
    let of = |primitive| {
        let (doc, m) = facing(
            square(0., 0., 0.05),
            square(0.2, 0., 0.01),
            (-0.2, 0.),
            lean,
            primitive,
        );
        seeded(&doc, m).expect("reads")
    };
    let (gap, distance) = (of(GAP), of(MeasurePrimitive::Distance { a: 0, b: 1 }));
    assert_eq!(gap.value.to_bits(), distance.value.to_bits());
    assert_eq!(gap.deriv.to_bits(), distance.deriv.to_bits());
}

/// **A 0.1 mm chamfer on one corner of a 100 mm plate moves its
/// sensitivity to a lean by less than the chamfer.**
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
