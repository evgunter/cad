//! PROBE (oneround/null-joint measurement branch only): a mint-site
//! record of a placeholder edge's joined points.

use crate::body::Body;
use crate::{EdgeKey, HalfEdgeKey};
use geom_brep::null_probe::{emit, enabled, f64_of, same_bits};
use geom_core::{Point3, Real, Tol};
use geom_core::SpanLocate;

fn bits3<T: Real>(a: &Point3<T>, b: &Point3<T>) -> Option<bool> {
    Some(same_bits(&a.x, &b.x)? && same_bits(&a.y, &b.y)? && same_bits(&a.z, &b.z)?)
}

fn dist<T: Real>(a: &Point3<T>, b: &Point3<T>) -> Option<f64> {
    let dx = f64_of(&a.x)? - f64_of(&b.x)?;
    let dy = f64_of(&a.y)? - f64_of(&b.y)?;
    let dz = f64_of(&a.z)? - f64_of(&b.z)?;
    Some((dx * dx + dy * dy + dz * dz).sqrt())
}

/// Records the placeholder edge `edge` just minted at `site`.
pub fn mint<T: SpanLocate>(site: &str, body: &Body<T>, edge: EdgeKey, p: Point3<T>, tol: Tol) {
    if !enabled() {
        return;
    }
    let eps = tol.eps();
    let Some(e) = body.get_edge(edge) else {
        emit(&format!("MINT\t{site}\tstale-edge"));
        return;
    };
    let vs = [e.he_plus, e.he_minus].map(|he| body.get_half_edge(he).map(|h| h.start));
    let (Some(v0), Some(v1)) = (vs[0], vs[1]) else {
        emit(&format!("MINT\t{site}\tstale-he"));
        return;
    };
    let pt = |v| body.get_vertex(v).and_then(|v| body.get_point(v.point)).copied();
    let (Some(a), Some(b)) = (pt(v0), pt(v1)) else {
        emit(&format!("MINT\t{site}\tstale-vertex"));
        return;
    };
    let placeholder = match body.get_curve_geom(e.curve) {
        Some(crate::null::CurveGeom::Certified(c)) => {
            if c.probe_is_placeholder() { "circle" } else { "OTHER-CARRIER" }
        }
        Some(crate::null::CurveGeom::NullScaffold(_)) => "nullscaffold",
        None => "stale-curve",
    };
    // The circle's endpoint evaluations against the vertices.
    let ends = match body.get_curve_geom(e.curve) {
        Some(crate::null::CurveGeom::Certified(c)) => {
            let (t0, t1) = c.params();
            let s = c.stored_carrier().eval(t0);
            let f = c.stored_carrier().eval(t1);
            format!(
                "start=p:{:?} end=p:{:?} start=a:{:?} end=b:{:?} |start-p|/eps={:?} |end-p|/eps={:?}",
                bits3(&s, &p),
                bits3(&f, &p),
                bits3(&s, &a),
                bits3(&f, &b),
                dist(&s, &p).map(|d| d / eps),
                dist(&f, &p).map(|d| d / eps),
            )
        }
        _ => String::from("ends=n/a"),
    };
    let rec = if v0 == v1 {
        format!("MINT\t{site}\tone\t{placeholder}\tp=a:{:?}\t{ends}", bits3(&p, &a))
    } else {
        format!(
            "MINT\t{site}\ttwo\t{placeholder}\tab_bitwise={:?}\tdist/eps={:?}\tp=a:{:?}\tp=b:{:?}\teps={eps:e}\t{ends}",
            bits3(&a, &b),
            dist(&a, &b).map(|d| d / eps),
            bits3(&p, &a),
            bits3(&p, &b),
        )
    };
    emit(&rec);
}

/// [`mint`] by one of the new edge's half-edges.
pub fn mint_he<T: SpanLocate>(site: &str, body: &Body<T>, he: HalfEdgeKey, p: Point3<T>, tol: Tol) {
    if !enabled() {
        return;
    }
    match body.get_half_edge(he) {
        Some(h) => mint(site, body, h.edge, p, tol),
        None => emit(&format!("MINT\t{site}\tstale-he")),
    }
}

/// [`mint_he`] where the new edge's carrier is the placeholder (the
/// `Chord` sugar's one-vertex arm), at its first vertex's point.
pub fn chord_mint<T: SpanLocate>(site: &str, body: &Body<T>, he: HalfEdgeKey, tol: Tol) {
    if !enabled() {
        return;
    }
    let Some(h) = body.get_half_edge(he) else { return };
    let Some(e) = body.get_edge(h.edge) else { return };
    let is_ph = matches!(body.get_curve_geom(e.curve),
        Some(crate::null::CurveGeom::Certified(c)) if c.probe_is_placeholder());
    if !is_ph {
        return;
    }
    let Some(p) = body.get_vertex(h.start).and_then(|v| body.get_point(v.point)).copied() else { return };
    mint(site, body, h.edge, p, tol);
}
