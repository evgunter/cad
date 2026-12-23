//! **An edge stated on a `SURFACE_CURVE` imports as the same edge
//! stated on its bare 3-D curve.** Open CASCADE writes this dialect by
//! default (`write.surfacecurve.mode` on): `EDGE_CURVE`'s curve is a
//! `SURFACE_CURVE`, or a `SEAM_CURVE` where a face meets itself, holding
//! the 3-D curve and the curve's pcurves. The FreeCAD corpus states the
//! bare curves, so each of its files re-stated on the wrapper has its
//! own plain import as the oracle.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::{FREECAD_FIXTURES, arena_census, freecad_fixture};
use geom_core::Tol;
use step_import::{ImportOptions, StepImport, StepImportError, import_step};

/// `text` with every `EDGE_CURVE`'s curve reference `#c` pointed at a new
/// record `wrap(c)`, and how many were re-pointed.
fn rewrap(text: &str, wrap: impl Fn(&str) -> String) -> (String, usize) {
    let mut out = String::new();
    let mut records = String::new();
    let mut rest = text;
    let mut n = 0;
    while let Some(at) = rest.find("EDGE_CURVE(") {
        let (head, tail) = rest.split_at(at);
        let end = tail.find(')').expect("the record closes");
        let mut args: Vec<String> = tail[..end]
            .split(',')
            .map(|a| a.trim().to_owned())
            .collect();
        let [_, _, _, curve, _] = args.as_mut_slice() else {
            panic!("an EDGE_CURVE has five arguments: {}", &tail[..end]);
        };
        let id = 900_000 + n;
        records.push_str(&format!("#{id} = {};\n", wrap(curve)));
        *curve = format!("#{id}");
        out.push_str(head);
        out.push_str(&args.join(","));
        rest = &tail[end..];
        n += 1;
    }
    let close = rest.rfind("ENDSEC;").expect("the DATA section closes");
    out.push_str(&rest[..close]);
    out.push_str(&records);
    out.push_str(&rest[close..]);
    (out, n)
}

fn import(text: &str) -> Result<StepImport, StepImportError> {
    import_step(text, &ImportOptions::default(), Tol::witness())
}

/// Every FreeCAD file re-stated on `keyword`'s wrapper imports as its
/// plain self. The sphere is one face with no edge to re-point.
fn every_freecad_file_imports_the_same_on(keyword: &str) {
    for name in FREECAD_FIXTURES.into_iter().filter(|n| *n != "sphere") {
        let plain = freecad_fixture(name);
        let (text, n) = rewrap(&plain, |c| format!("{keyword}('',{c},({c}),.PCURVE_S1.)"));
        assert!(n > 0, "{name}: re-points an edge");
        let solid = |text: &str| match import(text) {
            Ok(StepImport::Solid { body, .. }) => body,
            other => panic!("{name} on {keyword}: a solid, got {other:?}"),
        };
        let (bare, body) = (solid(&plain), solid(&text));
        assert_eq!(
            arena_census(&body),
            arena_census(&bare),
            "{name} on {keyword}"
        );
        let points = |b: &topo::Body<f64>| {
            b.points()
                .map(|(_, p)| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()])
                .collect::<Vec<_>>()
        };
        assert_eq!(
            points(&body),
            points(&bare),
            "{name} on {keyword}: its points"
        );
    }
}

#[test]
fn every_freecad_file_imports_the_same_on_surface_curves() {
    every_freecad_file_imports_the_same_on("SURFACE_CURVE");
}

#[test]
fn every_freecad_file_imports_the_same_on_seam_curves() {
    every_freecad_file_imports_the_same_on("SEAM_CURVE");
}

#[test]
fn every_freecad_file_imports_the_same_on_intersection_curves() {
    every_freecad_file_imports_the_same_on("INTERSECTION_CURVE");
}

#[test]
fn a_surface_curve_missing_an_argument_refuses_malformed() {
    let (text, _) = rewrap(&freecad_fixture("box"), |c| {
        format!("SURFACE_CURVE('',{c},({c}))")
    });
    let Err(StepImportError::MalformedRecord { expected, .. }) = import(&text) else {
        panic!("three arguments are no SURFACE_CURVE");
    };
    assert!(expected.starts_with("SURFACE_CURVE("), "{expected}");
}
