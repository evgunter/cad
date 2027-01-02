//! **What a STEP reader answers of a cell, and how a document saves it**
//! (`names/imported.rs`): every answer `step_import` can give against the
//! text that a saved name holds. That text is file data, so it is written
//! out here: a swapped or dropped field is a name that says another cell
//! of the same file, and nothing else would say so.
//!
//! Then three files whose cells have those answers, from the bytes to the
//! name table: a wall divided at a knot, a sphere, and a part that two
//! nested placements place.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use crate::fixture;
use editor_core::names::imported::{self, ImportedOrigin};
use editor_core::names::{EntityKey, Entry, StableName};
use editor_core::{
    EntityKind, EvalOptions, Evaluation, ImportFile, ImportUncertainty, Node, ProfileDoc,
    RecipeNodeId, RoleSeg,
};
use geom_core::Tol;
use step_import::{
    Division, EdgeOrigin, EdgeSource, FaceOrigin, FaceSource, KnotDirection, KnotLine, KnotSide,
    SingularPoint, VertexOrigin, WholeEdge,
};

const RIDGE: &[u8] = include_bytes!("../../step-import/tests/fixtures/c0-knot/ridge_u.step");
const SPHERE: &[u8] = include_bytes!("../../step-import/tests/fixtures/freecad/sphere.step");
const TWO_PARTS: &str =
    include_str!("../../step-import/tests/fixtures/freecad/twobody_importexport.step");

fn spelled(origin: &ImportedOrigin) -> String {
    let text = serde_json::to_string(origin).expect("a cell encodes");
    let back: ImportedOrigin = serde_json::from_str(&text).expect("and reads back");
    assert_eq!(&back, origin);
    text
}

fn face(origin: &FaceOrigin) -> String {
    spelled(&ImportedOrigin::Face(imported::FaceOrigin::from(origin)))
}

fn edge(origin: &EdgeOrigin) -> String {
    spelled(&ImportedOrigin::Edge(imported::EdgeOrigin::from(origin)))
}

fn vertex(origin: &VertexOrigin) -> String {
    spelled(&ImportedOrigin::Vertex(imported::VertexOrigin::from(
        origin,
    )))
}

fn line(face: u64, direction: KnotDirection, knot: usize) -> KnotLine {
    KnotLine {
        face,
        direction,
        knot,
    }
}

fn ends(start: u64, end: u64) -> Box<[VertexOrigin; 2]> {
    Box::new([VertexOrigin::Stated(start), VertexOrigin::Stated(end)])
}

/// **Every answer of a face.** Red if the reader's answer and the saved
/// text part anywhere in it, or if a set is saved in another order.
#[test]
fn a_faces_answers_are_saved_whole() {
    use KnotDirection::{U, V};
    use KnotSide::{Above, Below};
    let piece = FaceSource::Piece {
        of: 4,
        borders: BTreeSet::from([
            (line(4, V, 3), Above),
            (line(4, U, 2), Above),
            (line(4, U, 2), Below),
        ]),
        keeps: BTreeSet::from([
            EdgeSource::Whole(WholeEdge::Seam { face: 9 }),
            EdgeSource::Piece {
                of: WholeEdge::Stated(5),
                ends: ends(7, 6),
            },
        ]),
    };
    let whole = r#"{"Stated":11}"#;
    let part = concat!(
        r#"{"Piece":{"of":4,"borders":["#,
        r#"[{"face":4,"direction":"U","knot":2},"Below"],"#,
        r#"[{"face":4,"direction":"U","knot":2},"Above"],"#,
        r#"[{"face":4,"direction":"V","knot":3},"Above"]],"#,
        r#""keeps":[{"Whole":{"Seam":{"face":9}}},"#,
        r#"{"Piece":{"of":{"Stated":5},"ends":[{"Stated":7},{"Stated":6}]}}]}}"#
    );
    assert_eq!(
        face(&FaceOrigin::Of(FaceSource::Stated(11))),
        format!(r#"{{"Face":{{"Of":{whole}}}}}"#)
    );
    assert_eq!(
        face(&FaceOrigin::Of(piece.clone())),
        format!(r#"{{"Face":{{"Of":{part}}}}}"#)
    );
    assert_eq!(
        face(&FaceOrigin::Merged(BTreeSet::from([
            piece,
            FaceSource::Stated(11)
        ]))),
        format!(r#"{{"Face":{{"Merged":[{whole},{part}]}}}}"#)
    );
}

/// **Every answer of an edge**, each alone, and all of them in the one set
/// that a joined edge is.
#[test]
fn an_edges_answers_are_saved_whole() {
    let wholes = [
        (WholeEdge::Stated(21), r#"{"Stated":21}"#),
        (WholeEdge::Seam { face: 22 }, r#"{"Seam":{"face":22}}"#),
        (
            WholeEdge::Meridian { face: 22 },
            r#"{"Meridian":{"face":22}}"#,
        ),
        (
            WholeEdge::Wrap {
                face: 22,
                to: SingularPoint::North,
            },
            r#"{"Wrap":{"face":22,"to":"North"}}"#,
        ),
        (
            WholeEdge::Wrap {
                face: 22,
                to: SingularPoint::South,
            },
            r#"{"Wrap":{"face":22,"to":"South"}}"#,
        ),
        (
            WholeEdge::Wrap {
                face: 22,
                to: SingularPoint::Apex,
            },
            r#"{"Wrap":{"face":22,"to":"Apex"}}"#,
        ),
        (
            WholeEdge::KnotLine {
                line: line(23, KnotDirection::V, 1),
                ends: ends(25, 24),
            },
            concat!(
                r#"{"KnotLine":{"line":{"face":23,"direction":"V","knot":1},"#,
                r#""ends":[{"Stated":25},{"Stated":24}]}}"#
            ),
        ),
    ];
    for (whole, text) in &wholes {
        assert_eq!(
            edge(&EdgeOrigin::Of(EdgeSource::Whole(whole.clone()))),
            format!(r#"{{"Edge":{{"Of":{{"Whole":{text}}}}}}}"#)
        );
        assert_eq!(
            edge(&EdgeOrigin::Of(EdgeSource::Piece {
                of: whole.clone(),
                ends: ends(27, 26),
            })),
            format!(
                r#"{{"Edge":{{"Of":{{"Piece":{{"of":{text},"ends":[{{"Stated":27}},{{"Stated":26}}]}}}}}}}}"#
            )
        );
    }
    let joined = wholes
        .iter()
        .rev()
        .map(|(whole, _)| EdgeSource::Whole(whole.clone()))
        .collect();
    let texts: Vec<_> = (wholes.iter())
        .map(|(_, text)| format!(r#"{{"Whole":{text}}}"#))
        .collect();
    assert_eq!(
        edge(&EdgeOrigin::Joined(joined)),
        format!(r#"{{"Edge":{{"Joined":[{}]}}}}"#, texts.join(","))
    );
}

/// **Every answer of a vertex.**
#[test]
fn a_vertexs_answers_are_saved_whole() {
    let divided = |at| VertexOrigin::Division {
        edge: WholeEdge::Stated(31),
        at,
    };
    let rows = [
        (VertexOrigin::Stated(32), r#"{"Stated":32}"#.to_owned()),
        (
            VertexOrigin::Singular {
                face: 33,
                point: SingularPoint::North,
            },
            r#"{"Singular":{"face":33,"point":"North"}}"#.to_owned(),
        ),
        (
            VertexOrigin::Singular {
                face: 33,
                point: SingularPoint::South,
            },
            r#"{"Singular":{"face":33,"point":"South"}}"#.to_owned(),
        ),
        (
            VertexOrigin::Singular {
                face: 33,
                point: SingularPoint::Apex,
            },
            r#"{"Singular":{"face":33,"point":"Apex"}}"#.to_owned(),
        ),
    ]
    .into_iter()
    .chain(
        [
            (
                Division::CurveKnot { knot: 2 },
                r#"{"CurveKnot":{"knot":2}}"#,
            ),
            (
                Division::KnotLine {
                    line: line(34, KnotDirection::U, 5),
                    crossing: 3,
                },
                r#"{"KnotLine":{"line":{"face":34,"direction":"U","knot":5},"crossing":3}}"#,
            ),
            (Division::Seam { face: 35 }, r#"{"Seam":{"face":35}}"#),
            (
                Division::Wrap {
                    face: 35,
                    to: SingularPoint::Apex,
                },
                r#"{"Wrap":{"face":35,"to":"Apex"}}"#,
            ),
        ]
        .map(|(at, text)| {
            (
                divided(at),
                format!(r#"{{"Division":{{"edge":{{"Stated":31}},"at":{text}}}}}"#),
            )
        }),
    );
    for (origin, text) in rows {
        assert_eq!(vertex(&origin), format!(r#"{{"Vertex":{text}}}"#));
    }
}

// ---- Files, from the bytes to the names. ----

/// `bytes` imported and evaluated, and the import.
fn imported(bytes: &[u8]) -> (ProfileDoc, RecipeNodeId, Evaluation<f64>) {
    let (doc, node) = fixture::insert(
        ProfileDoc::empty_derived("spelled", Tol::witness()),
        Node::Import {
            file: ImportFile::new(bytes),
            uncertainty: ImportUncertainty::Declared,
            id: None,
        },
    );
    let ev = fixture::run(&doc, &EvalOptions::default());
    assert!(ev.usable(node).is_ok(), "{:?}", ev.node_error(node));
    (doc, node, ev)
}

/// Each name of `node`'s cells of `kind`, as it is saved, less the file's id.
fn saved(ev: &Evaluation<f64>, node: RecipeNodeId, kind: EntityKind) -> Vec<(String, EntityKey)> {
    let table = ev.table_at(node).expect("a table");
    let mut rows: Vec<_> = (table.iter())
        .filter(|(name, _)| name.kind == kind)
        .map(|(name, at)| match at {
            Entry::Unique(at) => (cell(name), at.key),
            tied @ Entry::Tied(_) => panic!("one cell for {name:?}, got {tied:?}"),
        })
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}

fn cell(name: &StableName) -> String {
    let [RoleSeg::Imported(cell)] = name.path.as_slice() else {
        panic!("an imported cell's name is one segment: {name:?}")
    };
    let text = serde_json::to_string(cell).expect("encodes");
    let (_, rest) = text
        .split_once(r#","solid":"#)
        .expect("the file, then the solid");
    format!(r#"{{"solid":{rest}"#)
}

fn sorted(mut rows: Vec<String>) -> Vec<String> {
    rows.sort();
    rows
}

/// The height of the vertex `key` of `node`'s body, in metres.
fn height(ev: &Evaluation<f64>, node: RecipeNodeId, key: EntityKey) -> f64 {
    let body = ev
        .usable(node)
        .ok()
        .unwrap()
        .payload
        .output_body(0)
        .unwrap();
    let EntityKey::Vertex(key) = key else {
        panic!("a vertex: {key:?}")
    };
    let point = body.body().get_vertex(key).unwrap().point;
    body.body().get_point(point).unwrap().z
}

/// **A wall with a crease, divided there**: `ridge_u.step`'s roof `#110`
/// runs from the wall over `#61`, at `x = 0`, to the one over `#66`, at
/// `x = 2`, and its second knot in `u` is at `x = 1`. So the part below the
/// knot keeps `#61` and the part above `#66`; the two arcs over the gables,
/// `#73` from `#10` and `#80` from `#16`, are each in two at their own second
/// knot.
#[test]
fn a_wall_divided_at_a_knot_is_named_by_its_sides_and_ends() {
    let (_, node, ev) = imported(RIDGE);
    let knot = r#"{"face":110,"direction":"U","knot":1}"#;
    let mid = |arc: u64| {
        format!(r#"{{"Division":{{"edge":{{"Stated":{arc}}},"at":{{"CurveKnot":{{"knot":1}}}}}}}}"#)
    };
    let half = |arc: u64, start: &str, end: &str| {
        format!(r#"{{"Piece":{{"of":{{"Stated":{arc}}},"ends":[{start},{end}]}}}}"#)
    };
    let at = |vertex: u64| format!(r#"{{"Stated":{vertex}}}"#);
    let roof = |side: &str, wall: u64, arcs: [String; 2]| {
        format!(
            r#"{{"Piece":{{"of":110,"borders":[[{knot},"{side}"]],"keeps":[{{"Whole":{{"Stated":{wall}}}}},{},{}]}}}}"#,
            arcs[0], arcs[1]
        )
    };
    let low = [(73, 10), (80, 16)].map(|(arc, from)| half(arc, &at(from), &mid(arc)));
    let high = [(73, 12), (80, 14)].map(|(arc, to)| half(arc, &mid(arc), &at(to)));

    let said = |kind: &str, of: String| format!(r#"{{"solid":160,"of":{{"{kind}":{of}}}}}"#);
    let of = |source: String| format!(r#"{{"Of":{source}}}"#);
    let names = |kind| -> Vec<String> {
        (saved(&ev, node, kind).into_iter())
            .map(|(n, _)| n)
            .collect()
    };
    let faces = [103, 122, 134, 146, 158].map(at).into_iter();
    let parts = [
        roof("Below", 61, low.clone()),
        roof("Above", 66, high.clone()),
    ];
    assert_eq!(
        names(EntityKind::Face),
        sorted(faces.chain(parts).map(|f| said("Face", of(f))).collect())
    );
    let whole = [21, 26, 31, 36, 41, 46, 51, 56, 61, 66].into_iter();
    let crease = format!(
        r#"{{"Whole":{{"KnotLine":{{"line":{knot},"ends":[{},{}]}}}}}}"#,
        mid(73),
        mid(80)
    );
    assert_eq!(
        names(EntityKind::Edge),
        sorted(
            (whole.map(|e| format!(r#"{{"Whole":{}}}"#, at(e))))
                .chain(low)
                .chain(high)
                .chain([crease])
                .map(|e| said("Edge", of(e)))
                .collect()
        )
    );
    assert_eq!(
        names(EntityKind::Vertex),
        sorted(
            [2, 4, 6, 8, 10, 12, 14, 16]
                .map(at)
                .into_iter()
                .chain([mid(73), mid(80)])
                .map(|v| said("Vertex", v))
                .collect()
        )
    );
}

/// **A sphere with no edge of its own**: `sphere.step`'s face `#17` has its
/// axis along `z`, and its one bound is a point, which is no cell. So both
/// vertices are poles that the reader makes, the north one on top, and the
/// edge between them is the sphere's meridian.
#[test]
fn a_spheres_poles_and_meridian_are_named_by_its_face() {
    let (_, node, ev) = imported(SPHERE);
    let names = |kind| -> Vec<String> {
        (saved(&ev, node, kind).into_iter())
            .map(|(n, _)| n)
            .collect()
    };
    assert_eq!(
        names(EntityKind::Face),
        [r#"{"solid":15,"of":{"Face":{"Of":{"Stated":17}}}}"#]
    );
    assert_eq!(
        names(EntityKind::Edge),
        [r#"{"solid":15,"of":{"Edge":{"Of":{"Whole":{"Meridian":{"face":17}}}}}}"#]
    );
    let vertices = saved(&ev, node, EntityKind::Vertex);
    let [(north, top), (south, foot)] = vertices.as_slice() else {
        panic!("two vertices: {vertices:?}")
    };
    for (name, pole) in [(north, "North"), (south, "South")] {
        assert_eq!(
            *name,
            format!(
                r#"{{"solid":15,"of":{{"Vertex":{{"Singular":{{"face":17,"point":"{pole}"}}}}}}}}"#
            )
        );
    }
    assert!(height(&ev, node, *top) > 0.0 && height(&ev, node, *foot) < 0.0);
}

/// FreeCAD's cube, `#37` in the representation `#36`, placed by `#9041` in
/// an assembly that `#9042` places in the file's root.
fn placed_twice() -> String {
    let at = TWO_PARTS.find("#192 = ").expect("its first placement");
    format!(
        "{}\
#9001 = ( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) );
#9002 = ( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNIT_ASSIGNED_CONTEXT((#9001)) \
REPRESENTATION_CONTEXT('','') );
#9021 = SHAPE_REPRESENTATION('',(#11,#9031),#9002);
#9022 = SHAPE_REPRESENTATION('',(#11,#9032),#9002);
#9031 = AXIS2_PLACEMENT_3D('',#9033,$,$);
#9032 = AXIS2_PLACEMENT_3D('',#9034,$,$);
#9033 = CARTESIAN_POINT('',(0.,0.,2.));
#9034 = CARTESIAN_POINT('',(0.,0.,40.));
#9041 = ( REPRESENTATION_RELATIONSHIP('','',#36,#9021) \
REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#9051) SHAPE_REPRESENTATION_RELATIONSHIP() );
#9042 = ( REPRESENTATION_RELATIONSHIP('','',#9021,#9022) \
REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#9052) SHAPE_REPRESENTATION_RELATIONSHIP() );
#9051 = ITEM_DEFINED_TRANSFORMATION('','',#11,#9031);
#9052 = ITEM_DEFINED_TRANSFORMATION('','',#11,#9032);
ENDSEC;
END-ISO-10303-21;
",
        &TWO_PARTS[..at]
    )
}

/// **A placed part's names say what places it, the nearest first**, and a
/// saved document keeps that.
#[test]
fn a_placed_parts_cells_say_what_places_it() {
    let (doc, node, ev) = imported(placed_twice().as_bytes());
    for (kind, cells) in [
        (EntityKind::Face, 6),
        (EntityKind::Edge, 12),
        (EntityKind::Vertex, 8),
    ] {
        let rows = saved(&ev, node, kind);
        assert_eq!(rows.len(), cells);
        for (name, key) in rows {
            assert!(
                name.starts_with(r#"{"solid":37,"placed_by":[9041,9042],"of":{"#),
                "{name}"
            );
            // The 1 mm cube stands on 42 mm, so both placements are in it.
            if kind == EntityKind::Vertex {
                let z = height(&ev, node, key) * 1e3;
                assert!((42.0 - 1e-9..43.0 + 1e-9).contains(&z), "{z}");
            }
        }
    }
    let body = doc.output(node, 0).unwrap();
    let name = (ev.table_at(node).unwrap().iter())
        .map(|(name, _)| name.clone())
        .find(|name| name.kind == EntityKind::Face)
        .unwrap();
    let painted = editor_core::apply(
        &doc,
        &editor_core::DocEdit::SetAppearance {
            body,
            name,
            attr: editor_core::appearance::Attr::Color(editor_core::appearance::Rgba8::opaque(
                1, 2, 3,
            )),
        },
        Tol::witness(),
    )
    .expect("paints")
    .doc;
    let text = editor_core::save(&painted, Tol::witness()).expect("saves");
    assert_eq!(
        editor_core::load(&text, Tol::witness()).expect("loads"),
        painted
    );
}
