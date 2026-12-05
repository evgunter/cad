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

fn short(s: String) -> String {
    s.chars().take(220).collect::<String>().replace('\t', " ")
}

/// Q1/Q2: before `fuse` mints its placeholder between `pa` (the joint's
/// first vertex) and `pb`, with `keep` surviving: the two keys, the
/// kernel's vertex-vertex verdict on the stored points (`boolean::ops`
/// `vertices_meet`'s door), the placeholder's two endpoint residuals,
/// and the dead vertex's fan re-certified at the kept point BEFORE the
/// mint (the move-first order).
pub fn fuse_pre<T: geom_core::Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    (pa, pb): (crate::VertexKey, crate::VertexKey),
    keep: crate::VertexKey,
    p: Point3<T>,
    tol: Tol,
) {
    if !enabled() {
        return;
    }
    let eps = tol.eps();
    let vtx = |v: crate::VertexKey| body.get_vertex(v).map(|d| (d.point, d.emanating));
    let (Some((ka, _)), Some((kb, _))) = (vtx(pa), vtx(pb)) else {
        emit("FUSEPRE\tstale");
        return;
    };
    let pt = |k| body.get_point(k).copied();
    let (Some(a), Some(b)) = (pt(ka), pt(kb)) else {
        emit("FUSEPRE\tstale-point");
        return;
    };
    let keys = if ka == kb { "one-key" } else { "two-keys" };
    let band = geom_core::Band::linear(tol).ok();
    let verdict = match band {
        Some(band) => match geom_core::k_stats::detached(|| geom_core::k_stats::decide_magnitude_reported(
            "probe_null_joint_vertices_meet",
            geom_core::Margin::norm3(a - b),
            band,
        )).0 {
            Ok((m, d)) => format!("{m:?} margin={d:e}"),
            Err(e) => short(format!("Escalated {e:?}")),
        },
        None => "no-band".into(),
    };
    let spec = geom_brep::EdgeCurveSpec::self_loop_circle_at(p);
    let c0 = spec.carrier.eval(spec.param_start);
    let c1 = spec.carrier.eval(spec.param_end);
    let ends = format!(
        "|c0-a|/eps={:?} |c1-b|/eps={:?}",
        dist(&c0, &a).map(|d| d / eps),
        dist(&c1, &b).map(|d| d / eps)
    );
    let dead = if keep == pa { pb } else { pa };
    let move_first = match (vtx(dead), body.get_vertex(keep).and_then(|d| body.get_point(d.point)).copied()) {
        (Some((_, Some(he))), Some(kp)) => match body.vertex_orbit(he) {
            Some(run) => match geom_core::k_stats::detached(|| body.certify_rebased_run(&run, kp, tol)).0 {
                Ok(()) => format!("Ok fan={}", run.len()),
                Err(e) => short(format!("Err {e:?}")),
            },
            None => "no-orbit".into(),
        },
        (Some((_, None)), _) => "no-fan".into(),
        _ => "stale".into(),
    };
    emit(&format!(
        "FUSEPRE\t{keys}\tbitwise={:?}\tdist/eps={:?}\tverdict={verdict}\t{ends}\tmovefirst={move_first}",
        bits3(&a, &b),
        dist(&a, &b).map(|d| d / eps),
    ));
}

/// Q1/Q2: what `fuse`'s mint and kill answered.
pub fn fuse_post(stage: &str, outcome: Result<(), String>) {
    if !enabled() {
        return;
    }
    match outcome {
        Ok(()) => emit(&format!("FUSEPOST\t{stage}\tOk")),
        Err(e) => emit(&format!("FUSEPOST\t{stage}\tErr {}", short(e))),
    }
}

/// Q3/Q4c: a rebind (`share_point`) or move (`move_vertices`) of
/// `vertices` onto `onto`'s point: per vertex whose stored point
/// differs from it, the distance, and every edge ending there with its
/// carrier's endpoint residual at the new point; any null edge touched.
pub fn rebind<T: SpanLocate>(door: &str, body: &Body<T>, vertices: &[crate::VertexKey], onto: Point3<T>) {
    if !enabled() {
        return;
    }
    let eps = Tol::witness().eps();
    let mut differ = 0usize;
    let mut maxd = 0.0f64;
    let mut worst_end = 0.0f64;
    let mut nulls = 0usize;
    let mut edges = 0usize;
    for &v in vertices {
        let Some(d) = body.get_vertex(v) else { continue };
        let Some(old) = body.get_point(d.point).copied() else { continue };
        let moved = bits3(&old, &onto) != Some(true);
        if moved {
            differ += 1;
            maxd = maxd.max(dist(&old, &onto).unwrap_or(f64::NAN) / eps);
        }
        let Some(he) = d.emanating else { continue };
        let Some(orbit) = body.vertex_orbit(he) else { continue };
        for h in orbit {
            let Some(hd) = body.get_half_edge(h) else { continue };
            let Some(e) = body.get_edge(hd.edge) else { continue };
            match body.get_curve_geom(e.curve) {
                Some(crate::null::CurveGeom::NullScaffold(_)) => nulls += 1,
                Some(crate::null::CurveGeom::Certified(c)) if moved => {
                    edges += 1;
                    let (t0, t1) = c.params();
                    let t = if e.he_plus == h { t0 } else { t1 };
                    let at = c.stored_carrier().eval(t);
                    worst_end = worst_end.max(dist(&at, &onto).unwrap_or(f64::NAN) / eps);
                }
                _ => {}
            }
        }
    }
    emit(&format!(
        "REBIND\t{door}\tvertices={}\tdiffer={differ}\tmax_dist/eps={maxd:e}\tedges_at_moved={edges}\tworst_end_residual/eps={worst_end:e}\tnull_edges_touched={nulls}",
        vertices.len()
    ));
}

/// [`rebind`] from a `T: Real` door: measured at `f64` only.
pub fn rebind_any<T: Real>(door: &str, body: &Body<T>, vertices: &[crate::VertexKey], onto: Point3<T>) {
    if !enabled() {
        return;
    }
    let any: &dyn std::any::Any = body;
    let onto_any: &dyn std::any::Any = &onto;
    match (any.downcast_ref::<Body<f64>>(), onto_any.downcast_ref::<Point3<f64>>()) {
        (Some(b), Some(p)) => rebind(door, b, vertices, *p),
        _ => emit(&format!("REBIND\t{door}\tnot-f64")),
    }
}
