//! `passes` of topo::solid_contain::curved_edges, copied, over geom-brep's Span.
use geom::{Curve3, StoresFoot};
use geom_brep::curve_pair::{Reading, Span, SpanRefusal};
use geom_core::k_stats::{Bracket, one_sided, step};
use geom_core::{Band, Margin, Point3, SizedPass};

pub const EPS: f64 = 1e-9;
pub fn band() -> Band { Band::new(EPS, 10.0 * EPS).unwrap() }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum P { Inside, Unplaced, End, Clear, Unwalked }

pub struct Edge<T: geom_core::Real> { pub c: Curve3<T>, pub s: (T, T) }

/// (answer, answered by the first reading, escalations left at the PR head, and on main)
pub fn passes<T: StoresFoot>(e: &Edge<T>, ray: &geom::Ray<T>, seed: Point3<T>) -> (P, bool, usize, usize) {
    let band = band();
    let run = |main: bool| {
        let f = Bracket::open();
        let r = go(e, ray, seed, band, main);
        (r, f.finish().escalations.len())
    };
    let ((p, first), n) = run(false);
    let (_, m) = run(true);
    (p, first, n, m)
}

fn go<T: StoresFoot>(e: &Edge<T>, ray: &geom::Ray<T>, seed: Point3<T>, band: Band, main: bool) -> (P, bool) {
    let carrier = &e.c;
    let near = geom::mid_param(e.s.0, e.s.1);
    let off = carrier.clearance(seed).map(|lower| one_sided(geom::CarrierRead::Clear, Margin::of(lower), band, "copy"));
    let clear = match &off {
        Some(off) => off.prunes(SizedPass::Positive).is_some(),
        None => step("copy", || matches!(carrier.foot(seed, near, band).on_carrier(band), Ok(geom::OnCarrier::Off)), |_| true),
    };
    if clear { return (P::Clear, true); }
    let p = nearest(e, ray, seed, near, band);
    if let Some(off) = off && (main || p != P::Clear) { let _ = off.answers(SizedPass::Positive); }
    (p, false)
}

fn nearest<T: StoresFoot>(e: &Edge<T>, ray: &geom::Ray<T>, seed: Point3<T>, mut near: T, band: Band) -> P {
    let carrier = &e.c;
    let span = Span::new(&e.c, e.s);
    let ray = ray.line();
    let mut r = seed;
    for _ in 0..8 {
        near = span.foot(r, near, band).seed();
        r = ray.foot(carrier.eval(near));
    }
    match span.read(r, near, band) {
        Ok(Reading::On { .. }) => P::Inside,
        Ok(Reading::Off) => P::Clear,
        Ok(Reading::End(_)) | Err(SpanRefusal::Place(_) | SpanRefusal::Both(_)) => P::End,
        Err(SpanRefusal::Carrier(r)) => match r.escalation() { Ok(_) => P::Unplaced, Err(_) => P::Unwalked },
    }
}
