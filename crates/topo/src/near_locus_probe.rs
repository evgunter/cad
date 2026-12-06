//! **Measurement only: the near run read from three loci.** For every
//! edge of a body with a certified curve, each face beside it reads its
//! near run ([`Keyed::near_from_edge`]) with the FROM locus changed and
//! nothing else: (a) the edge's own span, as the near run reads it; (b)
//! the edge's whole carrier, as the far run's locus takes it (a line
//! run on a long way both sides, a closed curve whole, a spline over its
//! whole domain); (c) the carrier over the parameter range the OTHER
//! face's boundary projects onto (a line or a circle only; sampled, so
//! a measurement and not a bound). The two wider loci are read as the
//! span's reading and the rest of the locus's, each part cut at its
//! kind's own counts ([`geom_brep::Chords::of`]), and the least kept.
//! The sine is the least, over interior points of the edge, of the sine
//! between the two surfaces' implicit gradients; `None` where a surface
//! has no implicit form.
#![allow(missing_docs)]
use geom::Curve3;
use geom_core::{Bounds, Decide, Point3};

use super::{Beside, Keyed, WedgeReach, edge_faces};
use crate::entity::{EdgeKey, FaceKey};

/// One face beside one edge, read three ways (metres, from below).
#[derive(Clone, Debug)]
pub struct Side {
    pub face: FaceKey,
    /// (a), (b), (c): the near run from the span, the whole carrier and
    /// the other face's extent. `None` inside: no part fails to meet
    /// what is shared. (c) is `None` outside where the carrier is no
    /// line or circle.
    pub span: Option<f64>,
    pub whole: Option<f64>,
    pub extent: Option<Option<f64>>,
    /// The far run from the edge's locus.
    pub far: f64,
    /// Sampled true distances from the strangers (as the near run names
    /// them) to the span and to the whole carrier, and the stranger
    /// nearest the whole carrier.
    pub truth_span: Option<f64>,
    pub truth_whole: Option<f64>,
    pub nearest: String,
}

/// One edge and its faces' readings.
#[derive(Clone, Debug)]
pub struct Row {
    pub edge: EdgeKey,
    pub faces: [FaceKey; 2],
    pub kind: &'static str,
    pub params: (f64, f64),
    pub sides: Vec<Side>,
    pub sine: Option<f64>,
}

impl Row {
    /// One JSON line, tagged with `body`.
    #[must_use]
    pub fn json(&self, body: &str) -> String {
        let o = |x: Option<f64>| x.map_or("null".to_string(), |x| format!("{x:e}"));
        let sides: Vec<String> = self
            .sides
            .iter()
            .map(|s| {
                format!(
                    "{{\"face\":\"{:?}\",\"ts\":{},\"tw\":{},\"nearest\":\"{}\",\"a\":{},\"b\":{},\"c\":{},\"c_na\":{},\"far\":{:e}}}",
                    s.face,
                    o(s.truth_span),
                    o(s.truth_whole),
                    s.nearest,
                    o(s.span),
                    o(s.whole),
                    o(s.extent.flatten()),
                    s.extent.is_none(),
                    s.far
                )
            })
            .collect();
        format!(
            "NEARLOCUS {{\"body\":\"{}\",\"edge\":\"{:?}\",\"faces\":[\"{:?}\",\"{:?}\"],\"kind\":\"{}\",\"params\":[{:e},{:e}],\"sine\":{},\"sides\":[{}]}}",
            body.replace('"', "'"),
            self.edge,
            self.faces[0],
            self.faces[1],
            self.kind,
            self.params.0,
            self.params.1,
            o(self.sine),
            sides.join(",")
        )
    }
}

fn mid<T: Bounds>(x: T) -> f64 {
    0.5 * (x.lo() + x.hi())
}

fn kind<T: geom_core::Real>(c: &Curve3<T>) -> &'static str {
    match c {
        Curve3::Line(_) => "line",
        Curve3::Circle(_) => "circle",
        Curve3::Ellipse(_) => "ellipse",
        Curve3::Spiric { .. } => "spiric",
        Curve3::Nurbs(_) => "nurbs",
        Curve3::Periodic(_) => "periodic",
    }
}

/// The parts of the whole carrier off the span `(t0, t1)`.
fn rest_of_whole<T: geom_core::Real + Bounds>(c: &Curve3<T>, (t0, t1): (f64, f64)) -> Vec<(f64, f64)> {
    let tau = core::f64::consts::TAU;
    let tiny = 1e-12;
    let closed = |period: f64| {
        if period - (t1 - t0) > tiny {
            vec![(t1, t0 + period)]
        } else {
            vec![]
        }
    };
    match c {
        Curve3::Line(_) => {
            let long = 1e4 * (1.0 + (t1 - t0).abs() + t0.abs() + t1.abs());
            vec![(t0 - long, t0), (t1, t1 + long)]
        }
        Curve3::Circle(_) | Curve3::Ellipse(_) | Curve3::Spiric { .. } => closed(tau),
        Curve3::Periodic(s) => closed(mid(s.period())),
        Curve3::Nurbs(s) => {
            let (d0, d1) = s.knot_values().domain();
            let (d0, d1) = (mid(d0), mid(d1));
            [(d0, t0), (t1, d1)]
                .into_iter()
                .filter(|(a, b)| b - a > tiny)
                .collect()
        }
    }
}

/// The parameter of `p`'s foot on a line or a circle carrier, `None` for
/// any other kind; a circle's is unwrapped to lie within a turn above `t0`.
fn foot_param<T: Decide + Bounds>(c: &Curve3<T>, p: Point3<T>, t0: f64) -> Option<f64> {
    let f = |q: Point3<T>| [mid(q.x), mid(q.y), mid(q.z)];
    let sub = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let at = |t: f64| f(c.eval(T::from_f64(t)));
    let q = f(p);
    match c {
        Curve3::Line(_) => {
            let (o, d) = (at(0.0), sub(at(1.0), at(0.0)));
            Some(dot(sub(q, o), d) / dot(d, d))
        }
        Curve3::Circle(_) => {
            let pi = core::f64::consts::PI;
            let (e0, e1, e2) = (at(0.0), at(0.5 * pi), at(pi));
            let centre = [
                0.5 * (e0[0] + e2[0]),
                0.5 * (e0[1] + e2[1]),
                0.5 * (e0[2] + e2[2]),
            ];
            let w = sub(q, centre);
            let a = dot(w, sub(e1, centre)).atan2(dot(w, sub(e0, centre)));
            Some(t0 + (a - t0).rem_euclid(core::f64::consts::TAU))
        }
        _ => None,
    }
}

/// The parts of the carrier the other face's boundary `points` project
/// onto, off the span `(t0, t1)`: for a line the hull of the feet; for a
/// circle the least arc holding every foot.
fn rest_of_extent<T: Decide + Bounds>(
    c: &Curve3<T>,
    (t0, t1): (f64, f64),
    points: &[Point3<T>],
) -> Option<Vec<(f64, f64)>> {
    let mut feet: Vec<f64> = points
        .iter()
        .map(|&p| foot_param(c, p, t0))
        .collect::<Option<_>>()?;
    let tiny = 1e-12;
    let keep = |v: Vec<(f64, f64)>| v.into_iter().filter(|(a, b)| b - a > tiny).collect();
    if c.as_line().is_some() {
        let lo = feet.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = feet.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        return Some(keep(vec![(lo, t0), (t1, hi)]));
    }
    // A circle: feet in [t0, t0 + τ); the span's own samples fill
    // [t0, t1]. The arc left out is the largest gap past t1.
    let tau = core::f64::consts::TAU;
    feet.extend([t0, t1]);
    feet.sort_by(f64::total_cmp);
    let mut gaps: Vec<(f64, f64)> = feet
        .windows(2)
        .map(|w| (w[0], w[1]))
        .filter(|&(a, _)| a >= t1 - tiny)
        .collect();
    gaps.push((*feet.last()?, t0 + tau));
    let (g0, g1) = gaps
        .into_iter()
        .max_by(|a, b| (a.1 - a.0).total_cmp(&(b.1 - b.0)))?;
    // Kept: (t1, g0) and (g1, t0 + τ), the latter read as (g1 - τ, t0).
    Some(keep(vec![(t1, g0), (g1 - tau, t0)]))
}

impl<T: Decide + Bounds> WedgeReach<'_, T> {
    /// The census over every edge of the body with a certified curve.
    #[must_use]
    pub fn near_locus_census(&self) -> Vec<Row> {
        let body = self.body;
        let keys: Vec<EdgeKey> = body.edges().map(|(k, _)| k).collect();
        keys.into_iter()
            .filter_map(|edge| self.near_locus_row(edge))
            .collect()
    }

    fn near_locus_row(&self, edge: EdgeKey) -> Option<Row> {
        let body = self.body;
        let curve = body.proven_edge(edge).certified()?;
        let (carrier, (p0, p1)) = (curve.carrier(), curve.params());
        let params = (mid(p0), mid(p1));
        let faces = edge_faces(body, edge);
        let stations = faces.map(|f| self.face_stations(f));
        let own = |keyed: &Keyed<T>| -> Vec<Point3<T>> {
            let mut pts: Vec<Point3<T>> = keyed.vertices.values().copied().collect();
            for &k in keyed.edges.keys() {
                if let Some(c) = body.proven_edge(k).certified() {
                    let (a, b) = c.params();
                    let (a, b) = (mid(a), mid(b));
                    pts.extend((0..=64).map(|i| {
                        c.carrier()
                            .eval(T::from_f64(a + (b - a) * f64::from(i) / 64.0))
                    }));
                }
            }
            pts
        };
        let len = |l: Option<geom_core::Lever<T>>| l.map(|l| l.length().lo());
        let least = |a: Option<f64>, b: Option<f64>| match (a, b) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        let n = if faces[0] == faces[1] { 1 } else { 2 };
        let sides = (0..n)
            .map(|side| {
                let (mine, other) = (&stations[side], &stations[1 - side]);
                let beside = if n == 1 {
                    Beside::Itself
                } else {
                    Beside::Face(&other.keyed)
                };
                let span = len(mine.keyed.near_from_edge(edge, &beside)?);
                let over = |rest: &[(f64, f64)]| -> Option<Option<f64>> {
                    let mut got = span;
                    for &(a, b) in rest {
                        let chords =
                            geom_brep::Chords::of(carrier, (T::from_f64(a), T::from_f64(b)));
                        got = least(
                            got,
                            len(mine.keyed.near_from_edge_over(edge, &beside, &chords)?),
                        );
                    }
                    Some(got)
                };
                let whole = over(&rest_of_whole(carrier, params))?;
                let extent = match rest_of_extent(carrier, params, &own(&other.keyed)) {
                    Some(rest) => Some(over(&rest)?),
                    None => None,
                };
                let far = mine.of.run_from_edge(carrier, (p0, p1)).length().lo();
                let (truth_span, truth_whole, nearest) =
                    self.truth(&mine.keyed, &beside, edge, carrier, params);
                Some(Side {
                    face: faces[side],
                    span,
                    whole,
                    extent,
                    far,
                    truth_span,
                    truth_whole,
                    nearest,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        let sine = self.sine_across(faces, carrier, params);
        Some(Row {
            edge,
            faces,
            kind: kind(carrier),
            params,
            sides,
            sine,
        })
    }

    /// Sampled distances from each stranger of `keyed` beside `edge`
    /// to the span and to the whole carrier (a line's and a circle's in
    /// closed form, any other's sampled over its whole locus).
    fn truth(
        &self,
        keyed: &Keyed<T>,
        beside: &Beside<'_, T>,
        #[cfg_attr(not(test), allow(unused_variables))] edge: EdgeKey,
        carrier: &Curve3<T>,
        (t0, t1): (f64, f64),
    ) -> (Option<f64>, Option<f64>, String) {
        let body = self.body;
        let f = |q: Point3<T>| [mid(q.x), mid(q.y), mid(q.z)];
        let on_both = |key: EdgeKey, uses: usize| match beside {
            Beside::Face(other) => other.edges.contains_key(&key),
            Beside::Itself => uses > 1,
            #[cfg(test)]
            Beside::Alone => key == edge,
        };
        let mut met: std::collections::BTreeSet<_> = keyed
            .edges
            .iter()
            .filter(|&(&k, p)| on_both(k, p.uses))
            .flat_map(|(_, p)| p.ends)
            .collect();
        if let Beside::Face(other) = beside {
            met.extend(keyed.vertices.keys().filter(|v| other.vertices.contains_key(v)));
        }
        type Eval<'e> = Box<dyn Fn(f64) -> [f64; 3] + 'e>;
        let mut parts: Vec<(String, Vec<[f64; 3]>, Option<(Eval<'_>, f64, f64)>)> = Vec::new();
        for (&k, p) in &keyed.edges {
            if on_both(k, p.uses) || p.ends.iter().any(|e| met.contains(e)) {
                continue;
            }
            let Some(c) = body.proven_edge(k).certified() else {
                continue;
            };
            let (a, b) = c.params();
            let (a, b) = (mid(a), mid(b));
            let pts = (0..=256)
                .map(|i| f(c.carrier().eval(T::from_f64(a + (b - a) * f64::from(i) / 256.0))))
                .collect();
            let carrier = c.carrier().clone();
            let eval: Eval<'_> = Box::new(move |t: f64| f(carrier.eval(T::from_f64(t))));
            parts.push((format!("{k:?}"), pts, Some((eval, a, b))));
        }
        for (v, &q) in &keyed.vertices {
            if !met.contains(v) {
                parts.push((format!("{v:?}"), vec![f(q)], None));
            }
        }
        if parts.is_empty() {
            return (None, None, String::new());
        }
        let sample = |a: f64, b: f64, n: u32| -> Vec<[f64; 3]> {
            (0..=n)
                .map(|i| f(carrier.eval(T::from_f64(a + (b - a) * f64::from(i) / f64::from(n)))))
                .collect()
        };
        let d = |a: [f64; 3], b: [f64; 3]| {
            ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
        };
        let span_pts = sample(t0, t1, 4096);
        let to_span = |q: [f64; 3]| span_pts.iter().map(|&p| d(p, q)).fold(f64::INFINITY, f64::min);
        let pi = core::f64::consts::PI;
        let at = |t: f64| f(carrier.eval(T::from_f64(t)));
        let whole_span = match carrier {
            Curve3::Nurbs(s) => {
                let (a, b) = s.knot_values().domain();
                (mid(a), mid(b))
            }
            Curve3::Periodic(s) => (t0, t0 + mid(s.period())),
            _ => (0.0, 2.0 * pi),
        };
        let whole_pts: Vec<[f64; 3]> = match carrier {
            Curve3::Line(_) | Curve3::Circle(_) => Vec::new(),
            _ => sample(whole_span.0, whole_span.1, 16384),
        };
        let to_whole = |q: [f64; 3]| -> f64 {
            let sub = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
            let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
            let norm = |a: [f64; 3]| dot(a, a).sqrt();
            match carrier {
                Curve3::Line(_) => {
                    let (o, dir) = (at(0.0), sub(at(1.0), at(0.0)));
                    let w = sub(q, o);
                    let along = dot(w, dir) / dot(dir, dir);
                    norm(sub(w, [dir[0] * along, dir[1] * along, dir[2] * along]))
                }
                Curve3::Circle(_) => {
                    let (e0, e1, e2) = (at(0.0), at(0.5 * pi), at(pi));
                    let c = [0.5 * (e0[0] + e2[0]), 0.5 * (e0[1] + e2[1]), 0.5 * (e0[2] + e2[2])];
                    let (x, y) = (sub(e0, c), sub(e1, c));
                    let r = norm(x);
                    let n = [
                        x[1] * y[2] - x[2] * y[1],
                        x[2] * y[0] - x[0] * y[2],
                        x[0] * y[1] - x[1] * y[0],
                    ];
                    let nn = norm(n);
                    let n = [n[0] / nn, n[1] / nn, n[2] / nn];
                    let w = sub(q, c);
                    let h = dot(w, n);
                    let rho = norm(sub(w, [n[0] * h, n[1] * h, n[2] * h]));
                    (h * h + (rho - r).powi(2)).sqrt()
                }
                _ => {
                    // The nearest sample, refined by a golden-section
                    // search over the carrier's parameter beside it.
                    let (mut best, mut at_i) = (f64::INFINITY, 0);
                    for (i, &p) in whole_pts.iter().enumerate() {
                        let e = d(p, q);
                        if e < best {
                            (best, at_i) = (e, i);
                        }
                    }
                    let (w0, w1) = whole_span;
                    let n = (whole_pts.len() - 1) as f64;
                    let par = |i: f64| w0 + (w1 - w0) * i / n;
                    let i = at_i as f64;
                    let (mut lo, mut hi) = (par((i - 1.0).max(0.0)), par((i + 1.0).min(n)));
                    let g = 0.5 * (5.0_f64.sqrt() - 1.0);
                    for _ in 0..60 {
                        let (m1, m2) = (hi - g * (hi - lo), lo + g * (hi - lo));
                        if d(at(m1), q) < d(at(m2), q) {
                            hi = m2;
                        } else {
                            lo = m1;
                        }
                    }
                    best.min(d(at(0.5 * (lo + hi)), q))
                }
            }
        };
        let mut ts = f64::INFINITY;
        let (mut tw, mut nearest) = (f64::INFINITY, String::new());
        for (name, pts, curve) in &parts {
            let mut best = (f64::INFINITY, 0);
            for (i, &q) in pts.iter().enumerate() {
                ts = ts.min(to_span(q));
                let w = to_whole(q);
                if w < best.0 {
                    best = (w, i);
                }
            }
            // Refined about the best sample: a golden-section search over
            // the two sample intervals beside it.
            if let Some((eval, a, b)) = curve {
                let n = (pts.len() - 1) as f64;
                let at = |i: f64| a + (b - a) * i / n;
                let i = best.1 as f64;
                let (mut lo, mut hi) = (at((i - 1.0).max(0.0)), at((i + 1.0).min(n)));
                let g = 0.5 * (5.0_f64.sqrt() - 1.0);
                for _ in 0..80 {
                    let (m1, m2) = (hi - g * (hi - lo), lo + g * (hi - lo));
                    if to_whole(eval(m1)) < to_whole(eval(m2)) {
                        hi = m2;
                    } else {
                        lo = m1;
                    }
                }
                best.0 = best.0.min(to_whole(eval(0.5 * (lo + hi))));
            }
            if best.0 < tw {
                tw = best.0;
                nearest.clone_from(name);
            }
        }
        (Some(ts), Some(tw), nearest)
    }

    fn sine_across(
        &self,
        faces: [FaceKey; 2],
        carrier: &Curve3<T>,
        (t0, t1): (f64, f64),
    ) -> Option<f64> {
        let body = self.body;
        let s = faces.map(|f| body.proven_face(f).surface().ok().cloned());
        let (sa, sb) = (s[0].as_ref()?, s[1].as_ref()?);
        let mut least = f64::INFINITY;
        for i in 1..16 {
            let t = t0 + (t1 - t0) * f64::from(i) / 16.0;
            let p = carrier.eval(T::from_f64(t));
            let g = |s| {
                let g = geom_brep::implicit::implicit_gradient(s, p);
                [mid(g.x), mid(g.y), mid(g.z)]
            };
            let (a, b) = (g(sa), g(sb));
            let cr = [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ];
            let n = |v: [f64; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            let sin = n(cr) / (n(a) * n(b));
            if !sin.is_finite() {
                return None;
            }
            least = least.min(sin);
        }
        Some(least)
    }
}

/// **The strangers' true distance to the other face, as a region**
/// (measurement only, `f64`). For `edge` and the face `mine` beside it,
/// every part of `mine`'s boundary that does not meet what the two faces
/// share is sampled (an edge at 1025 points, a vertex as itself). Each
/// sample's distance to the other face is the least of:
/// - its distance to the face's boundary, every edge sampled at 1025
///   points and read as the polyline through them;
/// - its distance to its foot on the face's surface, where that foot is
///   inside the face. On a plane the foot is the orthogonal projection,
///   and inside is the even-odd count of the boundary polylines'
///   crossings of a ray in the plane. On any other surface the foot is
///   twenty Newton steps on the implicit residual along its gradient, and
///   inside is the kernel's own placement (`census::face_holds` at
///   `band`): `In` counts, anything else does not.
///
/// Returns, per stranger, its name, its least distance, and where (the
/// sample and the method that read it).
impl WedgeReach<'_, f64> {
    #[must_use]
    pub fn strangers_to_face(
        &self,
        edge: EdgeKey,
        mine: FaceKey,
        band: geom_core::Band,
    ) -> Vec<(String, f64, [f64; 3], &'static str)> {
        let body = self.body;
        let faces = edge_faces(body, edge);
        let Some(side) = faces.iter().position(|&f| f == mine) else {
            return Vec::new();
        };
        let other = faces[1 - side];
        let stations = faces.map(|f| self.face_stations(f));
        let beside = if faces[0] == faces[1] {
            Beside::Itself
        } else {
            Beside::Face(&stations[1 - side].keyed)
        };
        let keyed = &stations[side].keyed;
        let on_both = |key: EdgeKey, uses: usize| match beside {
            Beside::Face(o) => o.edges.contains_key(&key),
            Beside::Itself => uses > 1,
            #[cfg(test)]
            Beside::Alone => key == edge,
        };
        let mut met: std::collections::BTreeSet<_> = keyed
            .edges
            .iter()
            .filter(|&(&k, p)| on_both(k, p.uses))
            .flat_map(|(_, p)| p.ends)
            .collect();
        if let Beside::Face(o) = beside {
            met.extend(keyed.vertices.keys().filter(|v| o.vertices.contains_key(v)));
        }
        let p3 = |q: Point3<f64>| [q.x, q.y, q.z];
        let sample = |k: EdgeKey| -> Option<Vec<[f64; 3]>> {
            let c = body.proven_edge(k).certified()?;
            let (a, b) = c.params();
            Some(
                (0..=1024)
                    .map(|i| p3(c.carrier().eval(a + (b - a) * f64::from(i) / 1024.0)))
                    .collect(),
            )
        };
        let mut parts: Vec<(String, Vec<[f64; 3]>)> = Vec::new();
        for (&k, p) in &keyed.edges {
            if on_both(k, p.uses) || p.ends.iter().any(|e| met.contains(e)) {
                continue;
            }
            if let Some(pts) = sample(k) {
                parts.push((format!("{k:?}"), pts));
            }
        }
        for (v, &q) in &keyed.vertices {
            if !met.contains(v) {
                parts.push((format!("{v:?}"), vec![p3(q)]));
            }
        }
        // The other face's boundary polylines.
        let polys: Vec<Vec<[f64; 3]>> = stations[1 - side]
            .keyed
            .edges
            .keys()
            .filter_map(|&k| sample(k))
            .collect();
        let sub = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let seg = |p: [f64; 3], a: [f64; 3], b: [f64; 3]| {
            let (ab, ap) = (sub(b, a), sub(p, a));
            let l = dot(ab, ab);
            let t = if l > 0.0 { (dot(ap, ab) / l).clamp(0.0, 1.0) } else { 0.0 };
            let q = [a[0] + t * ab[0], a[1] + t * ab[1], a[2] + t * ab[2]];
            dot(sub(p, q), sub(p, q)).sqrt()
        };
        let to_boundary = |p: [f64; 3]| {
            polys
                .iter()
                .flat_map(|l| l.windows(2).map(move |w| seg(p, w[0], w[1])))
                .fold(f64::INFINITY, f64::min)
        };
        let surface = body.proven_face(other).surface().ok().cloned();
        let plane = crate::face_normal::face_plane(body, other);
        let foot_inside = |p: [f64; 3]| -> Option<(f64, &'static str)> {
            if let Some(pl) = &plane {
                let n = [pl.normal.x, pl.normal.y, pl.normal.z];
                let o = p3(pl.origin);
                let h = dot(sub(p, o), n);
                let f = [p[0] - h * n[0], p[1] - h * n[1], p[2] - h * n[2]];
                // A frame in the plane, and the even-odd count of the
                // crossings of the ray from the foot along its first axis.
                let e1 = {
                    let t = if n[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
                    let k = dot(t, n);
                    let e = [t[0] - k * n[0], t[1] - k * n[1], t[2] - k * n[2]];
                    let l = dot(e, e).sqrt();
                    [e[0] / l, e[1] / l, e[2] / l]
                };
                let e2 = [
                    n[1] * e1[2] - n[2] * e1[1],
                    n[2] * e1[0] - n[0] * e1[2],
                    n[0] * e1[1] - n[1] * e1[0],
                ];
                let uv = |q: [f64; 3]| (dot(sub(q, f), e1), dot(sub(q, f), e2));
                let mut odd = false;
                for l in &polys {
                    for w in l.windows(2) {
                        let ((x0, y0), (x1, y1)) = (uv(w[0]), uv(w[1]));
                        if (y0 > 0.0) != (y1 > 0.0) {
                            let x = x0 + (x1 - x0) * (0.0 - y0) / (y1 - y0);
                            if x > 0.0 {
                                odd = !odd;
                            }
                        }
                    }
                }
                if !odd {
                    return None;
                }
                // A second reading of inside, the kernel's own, kept in
                // the label: the even-odd count is the measurement's.
                let mut errors = Vec::new();
                let held = crate::census::face_holds(
                    body,
                    other,
                    Point3::new(f[0], f[1], f[2]),
                    band,
                    "near_locus_probe",
                    &mut errors,
                );
                let how = match held {
                    Some(Some(crate::FaceContainment::In)) => "plane foot inside (even-odd; face_holds In)",
                    // The two readings disagree: the foot is not counted.
                    Some(Some(crate::FaceContainment::Out)) => return None,
                    Some(Some(_)) => "plane foot inside (even-odd; face_holds ON boundary)",
                    _ => "plane foot inside (even-odd; face_holds undecided)",
                };
                return Some((h.abs(), how));
            }
            let s = surface.as_ref()?;
            let mut q = Point3::new(p[0], p[1], p[2]);
            for _ in 0..20 {
                let r = geom_brep::implicit::implicit_residual(s, q);
                let g = geom_brep::implicit::implicit_gradient(s, q);
                let gg = g.dot(g);
                if !(gg > 0.0) || !r.is_finite() {
                    return None;
                }
                q = q - g * (r / gg);
            }
            let mut errors = Vec::new();
            let held = crate::census::face_holds(body, other, q, band, "near_locus_probe", &mut errors);
            matches!(held, Some(Some(crate::FaceContainment::In)))
                .then(|| (dot(sub(p, p3(q)), sub(p, p3(q))).sqrt(), "surface foot In (face_holds)"))
        };
        parts
            .into_iter()
            .map(|(name, pts)| {
                let mut best = (f64::INFINITY, [0.0; 3], "boundary");
                for p in pts {
                    let b = to_boundary(p);
                    if b < best.0 {
                        best = (b, p, "boundary");
                    }
                    if let Some((d, how)) = foot_inside(p) {
                        if d < best.0 {
                            best = (d, p, how);
                        }
                    }
                }
                (name, best.0, best.1, best.2)
            })
            .collect()
    }
}
