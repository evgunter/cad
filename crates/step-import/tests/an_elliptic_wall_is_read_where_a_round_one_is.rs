//! **An elliptic wall is read wherever its round twin is**: each row takes
//! one body on a circular wall, whose answer is settled, and the same body
//! with the section stretched along one axis, which keeps every contact
//! and every crossing of it.
//!
//! Written by the review of PR 10460. At its head `4dfd31b648` every row is
//! red on the oval body alone.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Tol};
use step_import::{ImportOptions, StepImport, StepImportError, import_step};
use topo::{AtRestBody, Body, Built, Cell, FaceKey, ValidationError};

macro_rules! file {
    ($name:literal) => {
        include_str!(concat!("fixtures/review_10460/", $name, ".stp"))
    };
}

fn import(text: &str) -> Result<AtRestBody<f64>, StepImportError> {
    match import_step(text, &ImportOptions::default(), Tol::witness())? {
        StepImport::Solid { body, .. } => Ok(body),
        StepImport::Wireframe { .. } => panic!("the file states a solid"),
    }
}

/// **A void pinched against its block's side is refused**: its wall touches
/// the side along a ruling, material on both sides and no edge on it.
///
/// `census::sweep_same_solid_tangent_lines` skips a pair that
/// `geom_brep::tangent_locus_kinds` does not name.
#[test]
fn a_void_pinched_on_its_blocks_side_is_refused() {
    for (what, text) in [
        ("round", file!("void_tangent_round")),
        ("oval", file!("void_tangent_oval")),
    ] {
        match import(text) {
            Ok(_) => panic!("{what}: a pinched body imports as valid"),
            Err(e) => assert!(e.to_string().contains("pinched together"), "{what}: {e}"),
        }
    }
}

/// **A plug's side that runs on past the bore it left is an overlap**, and
/// one that ends on the bore rests in it.
///
/// `census::wall_comes_back` answers `false`, which its caller reads as
/// clear, for any face or wall that is no circular cylinder.
#[test]
fn a_plug_through_the_far_side_of_its_bore_is_an_overlap() {
    for (what, bore, plug, x, overlaps) in [
        (
            "round, flush",
            file!("bore_round"),
            file!("plug_flush_round"),
            0.6,
            false,
        ),
        (
            "round, past",
            file!("bore_round"),
            file!("plug_past_round"),
            0.6,
            true,
        ),
        (
            "oval, flush",
            file!("bore_oval"),
            file!("plug_flush_oval"),
            0.75,
            false,
        ),
        (
            "oval, past",
            file!("bore_oval"),
            file!("plug_past_oval"),
            0.75,
            true,
        ),
    ] {
        let found = plugged(bore, plug, x);
        if overlaps {
            assert!(
                matches!(found[..], [ValidationError::TouchInterference { .. }]),
                "{what}: {found:?}"
            );
        } else {
            assert!(found.is_empty(), "{what}: {found:?}");
        }
    }
}

/// What the gate finds of `plug` in `bore`, handed the records of the
/// plug's edge at `(x, 0.8)` lying in the bore's wall.
fn plugged(bore: &str, plug: &str, x: f64) -> Vec<ValidationError> {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let host: Body<f64> = (*import(bore).unwrap()).clone();
    let mut body = host.clone();
    topo::graft_disjoint(&mut body, &import(plug).unwrap()).unwrap();
    let line = [0.2, 0.8].map(|z| Point3::new(x, 0.8, z));
    let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let on = |a, b| {
        [a, b]
            .into_iter()
            .zip(line)
            .all(|(v, p)| (at(v) - p).norm() < 1e-6)
    };
    let edges: Vec<_> = body
        .edges()
        .filter_map(|(e, _)| Some((e, body.edge_vertices(e)?)))
        .filter(|&(_, (a, b))| on(a, b) || on(b, a))
        .collect();
    let [(edge, (a, b))] = edges[..] else {
        panic!("one edge of the plug on the line: {edges:?}");
    };
    let mid = line[0] + (line[1] - line[0]) * 0.5;
    let faces: Vec<FaceKey> = host
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            let held = topo::test_support::face_holds(&host, f, mid, band);
            matches!(held, Ok(Some(topo::FaceContainment::In)))
        })
        .collect();
    let [face] = faces[..] else {
        panic!("one face of the bore holds the line: {faces:?}");
    };
    let rows = [Cell::Edge(edge), Cell::Vertex(a), Cell::Vertex(b)].map(|c| (c, Cell::Face(face)));
    let records = topo::test_support::records(&body, rows);
    match topo::finish(Built::of(body).recording(records), tol) {
        Ok(_) => Vec::new(),
        Err(refused) => refused.as_slice().to_vec(),
    }
}

/// **A flat side joins a half ellipse smoothly at import** as it does a
/// half circle: the slot of a slanted cutter.
///
/// `geom_brep::tangent_locus` has no arm for the pair, so the importer says
/// that the tangency has "no closed-form locus". It is a ruling
/// (`PlaneEllipticSection::TangentLine`).
#[test]
fn a_slot_with_oval_ends_imports() {
    for (what, text) in [("round", file!("slot_round")), ("oval", file!("slot_oval"))] {
        if let Err(e) = import(text) {
            panic!("{what}: {e}");
        }
    }
}

/// **A post three tenths of a nanometre from round imports under a leaned
/// cap**, as a round one and one a nanometre from round do.
///
/// The wall is stored as its mean circle, whose cut has its axes elsewhere
/// than the file's; `on_built`'s bound for two ellipses pairs their axes
/// and turns neither, so it reads the turn as a miss 33 times the gap.
#[test]
fn a_nearly_round_post_imports_under_a_leaned_cap() {
    if Tol::witness().eps().to_bits() != 1e-9_f64.to_bits() {
        return;
    }
    for (what, text) in [
        ("round", file!("leaned_cap_round")),
        ("nearly round", file!("leaned_cap_nearly_round")),
    ] {
        if let Err(e) = import(text) {
            panic!("{what}: {e}");
        }
    }
}
