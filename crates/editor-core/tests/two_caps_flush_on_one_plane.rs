//! **Two caps flush on one constant plane** (COINCIDE): a plate and a
//! pin, each a free profile extruded off its own sketch plane, so both
//! start caps lie on `z = 0`, the pin subtracted from the plate as the
//! Pattern and Boolean tools write it. No written value moves that
//! plane, so the door proves the two caps one carrier.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, insert, len};
use editor_core::{
    Bodies, BodyRead, Formula, LoopProgram, NamedCoincidence, Node, Operand, ProfileDoc,
    ProfileProgram, Proof, RecipeNodeId, TargetAxis,
};
use geom_core::Tol;

/// A free profile of `loop_` extruded `depth`.
fn extruded(
    doc: ProfileDoc,
    loop_: LoopProgram<Formula>,
    depth: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![loop_.into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(depth),
            slide: editor_core::straight(),
        },
    )
}

/// The plate, 10 mm square and 3 mm thick about its origin, and the
/// pin, a 1 mm circle at `x = −3 mm` 10 mm long: the GUI's defaults
/// and the values typed in the drive.
fn plate_and_pin() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    plate_and_pin_of(0.01)
}

/// [`plate_and_pin`] with the pin `depth` long.
fn plate_and_pin_of(depth: f64) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("two-caps-flush", Tol::witness());
    let (doc, plate) = extruded(
        doc,
        LoopProgram::Rectangle {
            centre: [len(0.0), len(0.0)].into(),
            width: len(0.01),
            height: len(0.01),
        },
        0.003,
    );
    let (doc, pin) = extruded(
        doc,
        LoopProgram::Circle {
            centre: [len(-0.003), len(0.0)].into(),
            radius: len(0.001),
        },
        depth,
    );
    (doc, plate, pin)
}

/// The subtract of `tool` from the plate: each of its rows with the
/// door's proof.
fn cut(
    doc: ProfileDoc,
    plate: RecipeNodeId,
    tool: Bodies<Formula>,
) -> Vec<(NamedCoincidence, Proof)> {
    let (doc, cut) = insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(Operand::Node(plate)),
            tool,
        },
    );
    let ev = fixture::run(&doc, &Default::default());
    let value = ev
        .usable(cut)
        .unwrap_or_else(|e| panic!("the subtract evaluates: {e:?}"));
    let rows = value.coincidences.to_vec();
    let proofs = editor_core::coincide::prove(
        &doc,
        &[(cut, &rows[..])],
        None,
        Tol::witness(),
        &editor_core::Stop::default(),
    )
    .expect("door");
    rows.into_iter().zip(proofs[0].iter().cloned()).collect()
}

/// Each row in the census's words: its relation, its site and its
/// proof.
fn lines(rows: &[(NamedCoincidence, Proof)]) -> Vec<String> {
    rows.iter()
        .map(|(row, proof)| {
            format!(
                "{:?} {:?} {}",
                row.relation,
                row.site,
                crate::coincidence_door::proof_words(proof)
            )
        })
        .collect()
}

/// The row of four pins in the pin's own space, stepped 3 mm along x.
fn row(doc: ProfileDoc, pin: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    let (doc, _, row) = fixture::row(doc, pin, ("k", 4), TargetAxis::X, 0.003);
    (doc, row)
}

/// The proofs of the plane rows among `rows`.
fn planes(rows: &[(NamedCoincidence, Proof)]) -> Vec<String> {
    rows.iter()
        .filter(|(row, _)| row.site == topo::DecisionSite::PlaneLadder)
        .map(|(_, proof)| crate::coincidence_door::proof_words(proof))
        .collect()
}

/// **A pin stood in a plate's space and subtracted proves every row**:
/// the pin's start cap flush with the plate's on `z = 0`, a plane pair
/// whose faces' gap is read over the pin's circular rim, and the pin's
/// rim on the plate's cap. Red where the door reads the two planes' gap
/// only through the rim's crests, which the tier does not reduce where
/// the gap is zero as a form: the plane row reads
/// `unproven/Numeric/OneConstruction`.
#[test]
fn a_pins_cap_flush_with_a_plates_proves_one_carrier() {
    let (doc, plate, pin) = plate_and_pin();
    let (doc, stood) = fixture::stood_in(doc, pin, plate);
    let rows = lines(&cut(doc, plate, Bodies::spelled(vec![stood.into()])));
    assert_eq!(
        rows,
        [
            "SameOriented PlaneLadder CarrierVerdict",
            "OnCarrier VertexFusion MarginIdentity",
            "OnCarrier VertexFusion MarginIdentity",
        ],
        "{rows:#?}"
    );
}

/// **A row of pins flush with a plate proves each cap one carrier**,
/// as the Pattern and Boolean tools write it: four pins stepped along
/// `x` in the pin's space, fused and the union stood in the plate's
/// space, or one member stood there alone. Each member's start cap on
/// the plate's is proven, and so are their rims' fusions on it; the
/// rows member 3 leaves where it grazes the plate's side wall (two
/// tangency witnesses, an on-carrier and a meeting fusion) are values,
/// unproven with one construction as the recourse. Red as
/// [`a_pins_cap_flush_with_a_plates_proves_one_carrier`] is.
#[test]
fn a_row_of_pins_flush_with_a_plate_proves_each_cap_one_carrier() {
    let (doc, plate, pin) = plate_and_pin();
    let (doc, row_) = row(doc, pin);
    let (doc, union) = insert(
        doc,
        Node::Union {
            members: Bodies::Family(BodyRead::plain(Operand::Node(row_))),
        },
    );
    let (doc, stood) = fixture::stood_in(doc, union, plate);
    let fused = cut(doc, plate, Bodies::spelled(vec![stood.into()]));

    let (doc, plate, pin) = plate_and_pin();
    let (doc, row_) = row(doc, pin);
    let target = fixture::space(&doc, plate);
    let (doc, member) = insert(
        doc,
        Node::place(
            BodyRead::indexed(row_, vec![Formula::count(1)]),
            Operand::Var(target),
            editor_core::stand().bundle(),
        ),
    );
    let one = cut(doc, plate, Bodies::spelled(vec![member.into()]));
    let fused = lines(&fused);
    let cap = "SameOriented PlaneLadder CarrierVerdict";
    let rim = "OnCarrier VertexFusion MarginIdentity";
    assert_eq!(
        fused,
        [
            cap,
            cap,
            cap,
            cap,
            "SurfaceTangent TangentWitness unproven/Numeric/OneConstruction",
            "SurfaceTangent TangentWitness unproven/Numeric/OneConstruction",
            "OnCarrier VertexFusion unproven/Numeric/OneConstruction",
            "Meet VertexFusion unproven/Numeric/OneConstruction",
            rim,
            rim,
            rim,
            rim,
            rim,
            rim,
        ],
        "fused {fused:#?}"
    );
    assert_eq!(
        planes(&one),
        ["CarrierVerdict"],
        "one member {:#?}",
        lines(&one)
    );
}

/// **A pin as deep as the plate proves its start cap and names one
/// variable at its end cap**: both start caps on `z = 0`, one plane at
/// every value, and the two end caps on the plate's depth and the
/// pin's, each its own value typed alike, so the end caps and their
/// rim's fusions hold at these values and are one plane where one value
/// is read for both. Red where the end caps' recourse is read off the
/// gap over the faces' boundaries, whose form over the pin's circular
/// rim is no difference of two symbols: that row reads
/// `unproven/Numeric/OneConstruction` beside its fusions' `OneVariable`.
#[test]
fn a_pin_as_deep_as_the_plate_names_one_variable_at_its_end_cap() {
    let (doc, plate, pin) = plate_and_pin_of(0.003);
    let (doc, stood) = fixture::stood_in(doc, pin, plate);
    let rows = lines(&cut(doc, plate, Bodies::spelled(vec![stood.into()])));
    let end = "unproven/Numeric/OneVariable";
    assert_eq!(
        rows,
        [
            format!("SameOriented PlaneLadder {end}"),
            "SameOriented PlaneLadder CarrierVerdict".to_owned(),
            "OnCarrier VertexFusion MarginIdentity".to_owned(),
            "OnCarrier VertexFusion MarginIdentity".to_owned(),
            format!("OnCarrier VertexFusion {end}"),
            format!("OnCarrier VertexFusion {end}"),
        ],
        "{rows:#?}"
    );
}
