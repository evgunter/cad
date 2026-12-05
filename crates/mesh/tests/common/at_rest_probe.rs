//! The rectangle measurement's at-rest probe (branch `tesslane/rectangle-measure`
//! only): each tier of validity a body passes, its faces' stored lifts, and
//! how it meshes. Printed, asserts nothing; run with `--nocapture`, once
//! with `CAD_MESH_RECTANGLES_ON_CHART_LANE=1` and once without.
#![allow(dead_code, clippy::print_stderr)]

use geom_core::Tol;
use topo::Body;

fn cut(s: String) -> String {
    s.chars().take(400).collect()
}

pub fn report(name: &str, body: &Body<f64>, deltas: &[f64]) {
    let tol = Tol::witness();
    let lane = if std::env::var("CAD_MESH_RECTANGLES_ON_CHART_LANE").is_ok_and(|v| v == "1") {
        "chart"
    } else {
        "main"
    };
    let tier = |r: Result<(), Vec<topo::ValidationError>>| match r {
        Ok(()) => "ok".to_string(),
        Err(e) => cut(format!("{} finding(s): {:?}", e.len(), e)),
    };
    eprintln!("AT-REST {name} :: tier1 validate: {}", tier(topo::validate(body)));
    eprintln!("AT-REST {name} :: tier2 validate_closed: {}", tier(topo::validate_closed(body)));
    eprintln!("AT-REST {name} :: tier3 validate_geometric: {}", tier(topo::validate_geometric(body, tol)));
    eprintln!(
        "AT-REST {name} :: finish (validate_completed): {}",
        tier(topo::test_support::validate_completed(body, tol))
    );
    for (fk, face) in body.faces() {
        let kind = body.face_surface(fk).map(|s| format!("{:?}", s.kind())).unwrap_or_default();
        let lift = match body.loop_lift(face.outer) {
            Ok(l) => format!("winding {:?}; rows {}", l.winding(), cut(format!("{:?}", l.iter().map(|r| format!("{r:?}")).collect::<Vec<_>>()))),
            Err(g) => format!("{g:?}"),
        };
        eprintln!("AT-REST {name} :: face {fk:?} {kind} rings {}: outer lift {lift}", face.rings.len());
    }
    for &d in deltas {
        let got = match mesh::tessellate(body, d, tol) {
            Ok(m) => format!("mesh {} triangles", mesh::validate::triangle_count(&m)),
            Err(e) => cut(format!("{e:?}")),
        };
        eprintln!("AT-REST {name} :: [{lane}] δ {d}: {got}");
    }
}
