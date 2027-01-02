//! **An axis is an endless line, and what is measured of it ends**
//! (ERROR-DESIGN E3): how far two axes stand apart is the offset of one
//! part's stretch of its own axis from the other's axis, and how near the
//! two lines pass is their `min distance`, wherever that is reached.
//!
//! So a pair of pins that lean a little have both numbers, and they differ;
//! a pair of struts that lean a lot have the second alone; and neither is
//! a `distance`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::atrest_operation_rows_quiet::rod;
use crate::blocks::run;
use crate::fixture::{self, AXES_APART, axes_apart, axis, band, wall};
use editor_core::{
    EditError, EntityKind, Evaluation, MeasurePrimitive, NodeErrorKind, OffsetOf, Operand,
    ProfileDoc, RecipeNodeId, SitedRef, StableName, ValuePayload, load, save,
};
use geom_core::{RigidMotion, Tol};

const LEAST: MeasurePrimitive<u32> = MeasurePrimitive::MinDistance { a: 0, b: 1 };
const OFFSET: MeasurePrimitive<u32> = MeasurePrimitive::Offset {
    of: OffsetOf::Cell(0),
    from: 1,
};

/// The motion that leans by `lean` about the y axis, then moves by `to`.
fn leant(lean: f64, to: [f64; 3]) -> RigidMotion<f64> {
    editor_core::rotate_then_translate([0.0, 1.0, 0.0], lean, to, band()).expect("a literal axis")
}

/// One rod of radius `r` and height `h` standing at the origin and one put
/// by `at`, each by its wall's first half.
fn pair(r: f64, h: f64, at: &RigidMotion<f64>) -> (ProfileDoc, [SitedRef; 2]) {
    let doc = ProfileDoc::empty_derived("axes-beside-parts", Tol::witness());
    let (doc, a) = rod(doc, (0.0, 0.0), r, 0.0, h);
    let (doc, b) = rod(doc, (0.0, 0.0), r, 0.0, h);
    let (doc, here) = fixture::in_world(doc, a, &RigidMotion::identity());
    let (doc, there) = fixture::in_world(doc, b, at);
    let half = |site, rod| {
        SitedRef::new(
            site,
            StableName {
                kind: EntityKind::Face,
                node: rod,
                path: vec![wall(&doc, rod, 0)],
            },
        )
    };
    let walls = [half(here, a), half(there, b)];
    (doc, walls)
}

/// `primitive` over `refs`, evaluated: its number, or why it has none.
fn read(
    doc: &ProfileDoc,
    primitive: MeasurePrimitive<u32>,
    refs: Vec<Operand>,
) -> Result<f64, String> {
    passes(doc, primitive, refs).map(|(value, _)| value)
}

/// [`read`], with how far off both parts two axes pass.
fn passes(
    doc: &ProfileDoc,
    primitive: MeasurePrimitive<u32>,
    refs: Vec<Operand>,
) -> Result<(f64, Option<f64>), String> {
    let (doc, measure) = fixture::measure_node(doc, primitive, refs);
    let ev = run(&doc);
    match ev.value(measure).map(|v| &v.payload) {
        Some(ValuePayload::Measure { value, off, .. }) => Ok((*value, *off)),
        Some(other) => panic!("a measure: {}", other.kind_name()),
        None => Err(refusal(&ev, measure).to_string()),
    }
}

fn refusal(ev: &Evaluation<f64>, measure: RecipeNodeId) -> &NodeErrorKind {
    &fixture::own_failure(ev, measure)
        .expect("a measure with no number failed itself")
        .kind
}

/// How far `got` stands from `want`, against what the run decides zero.
fn close(got: f64, want: f64, what: &str) {
    assert!(
        (got - want).abs() <= Tol::witness().eps(),
        "{what}: {got}, for {want}"
    );
}

/// **Two pins that lean a little stand apart, and their lines meet.** They
/// are 2 mm long and stand 10 mm apart, and one leans toward the other so
/// that its stretch moves by a tenth of ε: each one's offset from the
/// other's axis is 10 mm, and the `min distance` of the two lines is 0
/// where they meet, hundreds of kilometres off at ε 1e-9, and says how far
/// that is off both pins. At an ε so small that the place is past the run's
/// rounding reach, the `min distance` refuses, says how far off it is, and
/// offers the offset.
///
/// *Breaks if* an offset is read where the lines are stored or pass
/// closest, or the `min distance` reads a number past the reach.
#[test]
fn two_pins_that_lean_a_little_stand_apart_and_their_lines_meet() {
    let (apart, long, eps) = (0.01, 0.002, Tol::witness().eps());
    let lean = 0.1 * eps / long;
    let (doc, [a, b]) = pair(0.001, long, &leant(-lean, [apart, 0.0, 0.0]));
    for (of, from) in [(&a, &b), (&b, &a)] {
        let got = read(&doc, AXES_APART, axes_apart(of, from)).expect("a stretch along the axis");
        close(got, apart, "the pins' offset");
    }
    let least = passes(&doc, LEAST, vec![axis(a), axis(b)]);
    let away = apart / lean;
    if away < 0.9 * Tol::witness().rounding_reach().get() {
        let (least, off) = least.expect("within the reach");
        close(least, 0.0, "the lines meet");
        let (off, want) = (off.expect("two axes that lean"), away - 0.5 * long);
        assert!((off - want).abs() < 1e-6 * want, "{off}, for {want}");
    } else {
        let why = least.expect_err("past the reach");
        assert!(
            why.contains(&format!("{away:.3e} m")) && why.contains("offset(project("),
            "{away}: {why}"
        );
    }
}

/// **Two struts at 20° pass at a length and have no offset.** Each is cut
/// back four radii from where their axes pass closest, so that place is
/// beside neither: struts whose axes meet read 0, and ones held 1 mm past
/// each other read 1 mm, and each says that it is four radii off both. Neither strut's stretch of its axis stands at one
/// distance from the other's axis, so the offset refuses either way.
///
/// *Breaks if* a `min distance` is taken between the stretches, or the
/// offset reads a stretch that leans.
#[test]
fn two_struts_that_cross_off_their_ends_pass_at_a_length_and_have_no_offset() {
    let (r, h, turn) = (0.01, 0.2, 20f64.to_radians());
    // `a` stands from z = 0. `b` leans about its own start, which is four
    // radii along its axis from the place `a`'s axis has at −4r.
    let back = 4.0 * r;
    for past in [0.0, 0.001] {
        let to = [back * turn.sin(), past, back * turn.cos() - back];
        let (doc, [a, b]) = pair(r, h, &leant(turn, to));
        for (x, y) in [(&a, &b), (&b, &a)] {
            let axes = vec![axis(x.clone()), axis(y.clone())];
            let (least, off) = passes(&doc, LEAST, axes).expect("the lines pass near the parts");
            close(least, past, "the struts' axes");
            close(off.expect("two axes that lean"), back, "off both struts");
            let why = read(&doc, AXES_APART, axes_apart(x, y)).expect_err("a stretch that leans");
            assert!(why.contains("offset"), "{why}");
        }
    }
}

/// **Two axes in one direction pass at their separation**, and a point has
/// one distance from an axis, said as its offset or as its `min distance`
/// in either order.
#[test]
fn parallel_axes_pass_at_their_separation_and_a_point_has_one_distance_from_a_line() {
    let (doc, [a, b]) = pair(0.001, 0.02, &leant(0.0, [0.006, 0.008, 0.5]));
    let (from, line) = (axis(a), axis(b.clone()));
    let (least, off) = passes(&doc, LEAST, vec![from.clone(), line]).expect("parallel");
    close(least, 0.01, "two parallel axes");
    assert_eq!(off, None, "parallel lines pass closest everywhere");
    let corner = SitedRef::new(
        b.at,
        editor_core::test_support::selected(
            &run(&doc),
            b.at,
            &editor_core::Selector::of(editor_core::NamePat::of_kind(EntityKind::Vertex)),
        )
        .into_iter()
        .next()
        .expect("a rod has seam vertices"),
    );
    let point = Operand::from(corner);
    let one = read(&doc, OFFSET, vec![point.clone(), from.clone()]).expect("a point");
    assert!((0.009..=0.011).contains(&one), "{one}");
    for refs in [vec![point.clone(), from.clone()], vec![from, point]] {
        let least = read(&doc, LEAST, refs).expect("a point");
        assert_eq!(least.to_bits(), one.to_bits());
    }
}

/// **An axis has no `distance`, and an axis that is not projected no
/// `offset`**: each refuses as it is inserted, and a file that holds the
/// first refuses as it loads. Each refusal names what to write instead.
///
/// *Breaks if* the seat admits an axis, or a refusal leaves out a form.
#[test]
fn an_axis_refuses_where_it_is_written_and_says_what_to_write() {
    let (doc, [a, b]) = pair(0.001, 0.02, &leant(0.0, [0.01, 0.0, 0.0]));
    let axes = [axis(a), axis(b)];
    let refused = |primitive| {
        let sited = fixture::sited(primitive, &axes);
        let why = editor_core::measure(&doc, &[sited], Tol::witness())
            .map(|_| ())
            .expect_err("an axis");
        assert!(matches!(why, EditError::SlotVarKind { .. }), "{why:?}");
        why.to_string()
    };
    let distance = refused(MeasurePrimitive::Distance { a: 0, b: 1 });
    let offset = refused(OFFSET);

    let (doc, _) = fixture::measure_node(&doc, LEAST, axes.to_vec());
    let text = save(&doc, Tol::witness()).expect("saves");
    assert_eq!(text.matches("\"MinDistance\"").count(), 1, "one measure");
    let loaded = load(
        &text.replace("\"MinDistance\"", "\"Distance\""),
        Tol::witness(),
    )
    .expect_err("a file whose distance reads an axis")
    .to_string();
    for (said, forms) in [
        (
            &distance,
            &[
                "offset(point, from axis)",
                "offset(project(",
                "min distance(",
            ][..],
        ),
        (&offset, &["offset(project("][..]),
        (&loaded, &["offset(project(", "min distance("][..]),
    ] {
        for form in forms {
            assert!(said.contains(form), "`{form}` in: {said}");
        }
    }
}
