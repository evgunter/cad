//! **An elliptic wall is read wherever its round twin is**: each row takes
//! one body on a circular wall, whose answer is settled, and the same body
//! with the section stretched along one axis, which keeps every contact
//! and every crossing of it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Tol};
use step_import::{ImportOptions, StepImport, StepImportError, import_step};
use topo::{AtRestBody, Body, Built, Cell, FaceKey, ValidationError};

macro_rules! file {
    ($name:literal) => {
        include_str!(concat!("fixtures/elliptic-wall/", $name, ".stp"))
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

/// `leaned_cap_round.stp`'s post with its section's longer semi-axis `over`
/// more than one metre, in a file read to `eps`: the cap's edge printed as
/// the ellipse that its plane cuts the wall in, on that ellipse's own axes.
fn leaned_post(over: f64, eps: f64) -> String {
    let a = 1.0 + over;
    // The cap is `z = 1 + 0.2x + 0.1y`, so its edge is
    // `(0, 0, 1) + cos t (a, 0, 0.2a) + sin t (0, 1, 0.1)`.
    let (p, q) = ([a, 0.0, 0.2 * a], [0.0, 1.0, 0.1]);
    let dot = |x: [f64; 3], y: [f64; 3]| x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
    let t = 0.5 * (2.0 * dot(p, q)).atan2(dot(p, p) - dot(q, q));
    let (s, c) = t.sin_cos();
    let long = [0, 1, 2].map(|i| c * p[i] + s * q[i]);
    let short = [0, 1, 2].map(|i| c * q[i] - s * p[i]);
    let (major, minor) = (dot(long, long).sqrt(), dot(short, short).sqrt());
    let [x, y, z] = long.map(|v| v / major);
    let mut text = file!("leaned_cap_round").to_owned();
    for (from, to) in [
        (
            "(1.0, 0.0, 0.0));\n#2 ",
            format!("({a:?}, 0.0, 0.0));\n#2 "),
        ),
        (
            "(1.0, 0.0, 1.2)",
            format!("({a:?}, 0.0, {:?})", 1.0 + 0.2 * a),
        ),
        (
            "(-1.0, 1.2246467991473532E-16, 0.0)",
            format!("({:?}, 0.0, 0.0)", -a),
        ),
        (
            "(-1.0, 1.2246467991473532E-16, 0.8)",
            format!("({:?}, 0.0, {:?})", -a, 1.0 - 0.2 * a),
        ),
        (
            "(1.0, 0.0, 0.0));\n#10 ",
            format!("({a:?}, 0.0, 0.0));\n#10 "),
        ),
        (", 1.0, 1.0)", format!(", {a:?}, 1.0)")),
        (
            "(0.8728715609439696, 0.43643578047198456, 0.2182178902359924)",
            format!("({x:?}, {y:?}, {z:?})"),
        ),
        ("1.02469507659596, 1.0)", format!("{major:?}, {minor:?})")),
        ("LENGTH_MEASURE(1.E-09)", format!("LENGTH_MEASURE({eps:E})")),
    ] {
        assert!(text.contains(from), "the fixture states {from}");
        text = text.replace(from, &to);
    }
    text
}

/// **A post imports under a leaned cap however near round it is**: across
/// the whole range where the wall is stored as its mean circle, over the
/// edge of that range and past it. The mean circle's cut has its axes
/// elsewhere than the file's ellipse, which says nothing of how far apart
/// the two stand.
#[test]
fn a_nearly_round_post_imports_under_a_leaned_cap() {
    let eps = Tol::witness().eps();
    for over in [
        0.0, 0.01, 0.1, 0.3, 0.45, 0.499, 0.5, 0.501, 0.55, 0.7, 1.0, 1.5, 2.0, 5.0, 10.0, 30.0,
        1e3,
    ] {
        if let Err(e) = import(&leaned_post(over * eps, eps)) {
            panic!("{over} ε from round: {e}");
        }
    }
}
