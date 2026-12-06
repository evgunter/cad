//! **The two asks beside what two faces share** (`docs/DESIGN.md`
//! `[topology.tiers]`), asked of each pair of faces that share an edge or
//! a vertex before any cell of the pair is read:
//!
//! - each part of either face's boundary that does not meet what they
//!   share ([`Keyed::parts_beside`]) is asked its least distance to the
//!   other face as trimmed ([`distance_to_face`]): more than the band
//!   clears it, and a reading inside the band refuses naming the part,
//!   the face and the gap;
//! - a face with no such part is asked for a point certified more than
//!   the band from the other face ([`a_point_clear_of`]): that is what
//!   "neither face lies wholly within the band of the other" asks.
//!
//! **A distance to the face, never to its surface run on.** The low end
//! is the least, over pairs of a piece of the part and a cell of the
//! other face's window, of their enclosures' separation, every cell its
//! window's region decides [`CellRegion::Outside`] dropped: the window
//! holds the face ([`window_of`]), a cell decided outside holds no point
//! of it, so every point of the face lies in a kept cell, and a kept
//! cell's enclosure holds its points. Cells neither decided are kept,
//! which only lowers the bound. Each piece is also read off the face's
//! whole carrier where it has a closed form (a plane, a sphere, a
//! cylinder, a torus or a spindle sheet), a distance to the whole carrier
//! and so to any part of it from below; off a plane a straight piece is
//! read exactly in any pose, where its box is as thick as it is long. The high end is a distance between a
//! point of the part and a point certainly on the face: a point of the
//! face's boundary ([`NearRun`]'s high end, over every boundary edge and
//! vertex of the face, each over its own span), or the centre station
//! of a cell decided [`CellRegion::Inside`], every point of which is a
//! point of the face. A station of a cell not decided inside is never
//! taken as on the face. Nothing asks where on the face the least is
//! attained.
//!
//! Each reading is refined best-first (the pair holding the least low,
//! its wider side halved) until its low end passes the band or its high
//! end falls inside it, under [`RUN_CUTS`]; the boundary's bracket is
//! first cut to where it decides, under a quarter of that.

use geom_brep::{NearRun, RunFrom, RunPart};
use geom_core::Real as _;

use super::{
    Band, Cell, CellBudget, CellRegion, EngineRefusal, FaceContainment, Interval, Margin, NearPart,
    Point3, RegionMemo, SELF_INTERSECTION_GAP, Shared, Sign, Which, Window, separation,
};
use crate::cell_region::centre;
use crate::injective::near_run::{Keyed, PartAt, RUN_CUTS};

/// What one reading of a distance to a face came to.
#[derive(Clone, Copy, Debug)]
pub(super) enum Read {
    /// More than the band: the low end passed.
    Clear,
    /// A distance found within the band: the two points' distance.
    InBand(Interval),
    /// Neither, at [`RUN_CUTS`] cuts or with nothing left to cut.
    Undecided,
}

/// A piece of a part: its parameter range (`None` for a point), its
/// enclosure, and a point of the part in it.
#[derive(Clone, Debug)]
struct Piece {
    t: Option<(f64, f64)>,
    enc: Point3<Interval>,
    on: Point3<Interval>,
    /// Its distance from the other face's carrier plane, from below:
    /// zero where the face is no plane.
    floor: f64,
}

/// A live pair: a piece and a kept cell, and their separation's low end.
#[derive(Clone, Debug)]
struct Pair {
    piece: Piece,
    cell: Cell,
    low: f64,
}

/// The low end of an enclosure, poison reading zero.
fn lo(x: Interval) -> f64 {
    use geom_core::spline::SpanLocate as _;
    x.structure_bracket().map_or(0.0, |(l, _)| l.max(0.0))
}

fn hi(x: Interval) -> f64 {
    use geom_core::spline::SpanLocate as _;
    x.structure_bracket().map_or(f64::INFINITY, |(_, h)| h)
}

/// The diameter of an enclosure's box.
fn width(enc: &Point3<Interval>) -> f64 {
    let d = |x: Interval| hi(x) - lo_signed(x);
    (d(enc.x).powi(2) + d(enc.y).powi(2) + d(enc.z).powi(2)).sqrt()
}

fn lo_signed(x: Interval) -> f64 {
    use geom_core::spline::SpanLocate as _;
    x.structure_bracket().map_or(f64::NEG_INFINITY, |(l, _)| l)
}

/// Whether `d` is decided more than the band, at the gap's site.
fn past_the_band(d: f64, band: Band) -> bool {
    matches!(
        crate::validate::decide(
            SELF_INTERSECTION_GAP,
            Margin::of(Interval::from_f64(d)),
            band
        ),
        Ok(Sign::Positive)
    )
}

/// **A point of `cell` near `p`**, in its chart: a guess, three
/// Gauss-Newton steps toward the foot of `p` from the cell's centre, each
/// clamped to the cell. Every point of a cell decided inside is a point
/// of the face, so the distance to whatever this returns is a distance
/// to the face; nothing rests on its being the nearest.
fn nearest_in(surface: &geom::Surface<Interval>, cell: Cell, p: &Point3<Interval>) -> (f64, f64) {
    let mid = |x: Interval| geom::mid_param(lo_signed(x), hi(x));
    let target = p.map(mid);
    let (mut u, mut v) = centre(cell.u, cell.v);
    for _ in 0..3 {
        let jet = surface.point_jet(u, v);
        let (s, su, sv) = (jet.point.map(mid), jet.du.map(mid), jet.dv.map(mid));
        let r = s - target;
        let (a, b, c) = (su.dot(su), su.dot(sv), sv.dot(sv));
        let (g, h) = (su.dot(r), sv.dot(r));
        let det = a * c - b * b;
        if !(det.is_finite() && det > 0.0) {
            break;
        }
        let du = (c * g - b * h) / det;
        let dv = (a * h - b * g) / det;
        let next = (
            (u - du).clamp(cell.u.0, cell.u.1),
            (v - dv).clamp(cell.v.0, cell.v.1),
        );
        if !(next.0.is_finite() && next.1.is_finite()) {
            break;
        }
        (u, v) = next;
    }
    (u, v)
}

/// **A point of the part in `piece` near `toward`**: on an edge, the
/// curve at the parameter where `toward`'s foot on the piece's chord
/// falls, clamped to the piece; a point part is itself. A point of the
/// part whichever parameter is taken.
fn point_on(
    at: &PartAt<'_, Interval>,
    piece: &Piece,
    toward: &Point3<Interval>,
) -> Point3<Interval> {
    let (PartAt::Edge(carrier, _), Some((t0, t1))) = (at, piece.t) else {
        return piece.on;
    };
    let mid = |x: Interval| geom::mid_param(lo_signed(x), hi(x));
    let (a, b) = (
        carrier.eval(Interval::from_f64(t0)).map(mid),
        carrier.eval(Interval::from_f64(t1)).map(mid),
    );
    let d = b - a;
    let dd = d.dot(d);
    let f = if dd > 0.0 {
        ((toward.map(mid) - a).dot(d) / dd).clamp(0.0, 1.0)
    } else {
        0.5
    };
    carrier.eval(Interval::from_f64(t0 + (t1 - t0) * f))
}

/// **How far the box `b` stands off `surface`'s whole carrier, from
/// below**, in closed form where the carrier has one: off a plane its
/// height; off a sphere `| |p − c| − r |`; off a cylinder `|ρ − r|`, `ρ`
/// the distance from the axis; off a torus or a spindle sheet
/// `| √((ρ − R)² + h²) − r |`, the distance from the core circle less the
/// minor radius (a spindle sheet is a part of that self-crossing torus,
/// so the distance to the whole is one to the sheet from below); off a
/// cone of half-angle `α` the lesser of `|ρ cos α ∓ h sin α|`, `h` along
/// the axis from the apex (the double cone's two lines in the point's
/// meridian plane, so a distance to either nappe from below). Zero
/// where the box straddles the carrier, and for any other carrier. A
/// distance to the whole carrier is one to any part of it from below: it
/// may clear a part of a face, never refuse one.
fn off_carrier(surface: &geom::Surface<Interval>, b: &Point3<Interval>) -> f64 {
    let magnitude = |x: Interval| {
        if lo_signed(x) > 0.0 {
            lo_signed(x)
        } else if hi(x) < 0.0 {
            -hi(x)
        } else {
            0.0
        }
    };
    let around = |frame: &geom::Frame<Interval>| {
        let (o, a) = (frame.origin(), frame.axis_unit().get());
        let w = *b - o;
        let along = w.dot(a);
        let across = w - a * along;
        (across.norm(), along)
    };
    match surface {
        geom::Surface::Plane { frame } => off_plane(frame, &[*b]),
        geom::Surface::Sphere { frame, radius } => {
            magnitude((*b - frame.origin()).norm() - radius.get())
        }
        geom::Surface::Cylinder { frame, radius } => magnitude(around(frame).0 - radius.get()),
        geom::Surface::Torus { frame, ring } => {
            let (rho, h) = around(frame);
            let core = ((rho - ring.major_radius()).powi(2) + h.powi(2)).sqrt();
            magnitude(core - ring.minor_radius())
        }
        geom::Surface::Spindle { frame, sheet } => {
            let (rho, h) = around(frame);
            let core = ((rho - sheet.major_radius().abs()).powi(2) + h.powi(2)).sqrt();
            magnitude(core - sheet.minor_radius())
        }
        geom::Surface::Cone { frame, half_angle } => {
            // In the meridian plane through the point the double cone is
            // two whole lines through the apex; a cone face's nappe is
            // part of it, so the lesser distance to the two lines is one
            // to the face's carrier from below.
            let (rho, h) = around(frame);
            let (sin, cos) = half_angle.sin_cos();
            magnitude(rho * cos - h * sin).min(magnitude(rho * cos + h * sin))
        }
        _ => 0.0,
    }
}

/// **How far the points of the box `b` stand off the whole carrier**, an
/// enclosure of the distance from a point of `b` to the carrier: off a
/// plane `|height|`, off a sphere `| |p − c| − r |`, off a cylinder
/// `|ρ − r|`, off a ring torus `| √((ρ − R)² + h²) − r |`, each the exact
/// distance to that carrier. `None` for any other carrier.
fn carrier_distance(surface: &geom::Surface<Interval>, b: &Point3<Interval>) -> Option<Interval> {
    let around = |frame: &geom::Frame<Interval>| {
        let (o, a) = (frame.origin(), frame.axis_unit().get());
        let w = *b - o;
        let along = w.dot(a);
        let across = w - a * along;
        (across.norm(), along)
    };
    let d = match surface {
        geom::Surface::Plane { frame } => (*b - frame.origin()).dot(frame.axis_unit().get()),
        geom::Surface::Sphere { frame, radius } => (*b - frame.origin()).norm() - radius.get(),
        geom::Surface::Cylinder { frame, radius } => around(frame).0 - radius.get(),
        geom::Surface::Torus { frame, ring } => {
            let (rho, h) = around(frame);
            ((rho - ring.major_radius()).powi(2) + h.powi(2)).sqrt() - ring.minor_radius()
        }
        _ => return None,
    };
    Some(d.abs())
}

/// **The carrier's reach**, from below: no point nearer the carrier than
/// this has two nearest points on it. A plane's is unbounded, a sphere's
/// or a cylinder's its radius, a ring torus's the lesser of its minor
/// radius and the gap from its axis to its tube (`R − r`). `None` for any
/// other carrier (a spindle sheet or a cone reaches nothing at its apex;
/// a spline has no closed form here).
fn carrier_reach(surface: &geom::Surface<Interval>) -> Option<f64> {
    let r = match surface {
        geom::Surface::Plane { .. } => f64::INFINITY,
        geom::Surface::Sphere { radius, .. } | geom::Surface::Cylinder { radius, .. } => {
            lo_signed(radius.get())
        }
        geom::Surface::Torus { ring, .. } => {
            let (big, small) = (ring.major_radius(), ring.minor_radius());
            lo_signed(small).min(lo_signed(big) - hi(small))
        }
        _ => return None,
    };
    (r > 0.0).then_some(r)
}

/// **How many pieces of a part [`by_placement`] reads**: each is one
/// enclosure and one closed-form distance, with a placement only where a
/// run of pieces near the carrier starts.
const PLACEMENT_PIECES: u32 = 1 << 16;

/// **The part read by placement beside a trim it is clear of**
/// (`docs/DESIGN.md` `[topology.tiers]`; the orchestrator's ruling A on
/// `embed/near-run`, 2026-12-06): `trim_low` is a distance from the part
/// to the face's trim from below, past the band.
///
/// Let `L` be the lesser of `trim_low` and a quarter of the carrier's
/// reach. No carrier point within `L` of the part is a trim point, so
/// each connected set of such points lies wholly on the face or wholly
/// off it.
///
/// **Why one placement answers for a run of pieces.** The part is read in
/// pieces, in order along it. For a piece every point of which lies
/// within `L` of the carrier, the carrier points within `L` of the piece
/// are the union, over its points `c`, of the ball of radius `L` about
/// `c` cut by the carrier: each cut is one disc (its radius is under the
/// carrier's reach and its centre nearer the carrier than its radius),
/// and the discs move continuously along the connected piece, so the
/// union is one connected set. Two consecutive pieces share an end, whose
/// disc lies in both sets, so a run of consecutive such pieces is one
/// connected set too, on the face or off it as a whole. The number of
/// connected sets of carrier points within the band of the part is never
/// counted: each is met by a run, and each run is placed.
///
/// A piece's carrier distance is bounded above by its middle's plus the
/// piece's reach about its middle (the distance to the carrier moves no
/// faster than the point), and below by its enclosure's. A piece more
/// than the band off the carrier holds nothing near the face and ends a
/// run. A piece within `L`: at a run's start, ONE station, the foot of
/// its middle on the carrier, is placed by the face's point door as it
/// stands (`RegionMemo::station`). `Out`: the run is off the face; its
/// pieces clear. `In`: the face near the run is the carrier near it, so
/// the piece refuses where a station within the band of it is found, and
/// is cut where its carrier distance straddles the band. Any other piece
/// is cut, which ends the run. `None` where this reading does not decide:
/// a carrier with no closed form or reach here, `L` not past the band, a
/// station on the chart's singular set or not within `L` of the piece,
/// the door answering neither `In` nor `Out`, a window read through a
/// motion, or [`PLACEMENT_PIECES`] read; the cell reading then runs.
fn by_placement<T: geom_brep::ScalarLanes + geom_core::CertifiedBounds>(
    at: &PartAt<'_, Interval>,
    (w, side_b, index): (&Window<'_, T>, bool, usize),
    trim_low: f64,
    region: &mut RegionMemo,
    band: Band,
) -> Option<Read> {
    if w.placed.is_some() {
        return None;
    }
    let surface = &w.surface;
    let reach = carrier_reach(surface)?;
    let l = trim_low.min(0.25 * reach);
    if !past_the_band(l, band) {
        return None;
    }
    let mut pieces: Vec<Option<(f64, f64)>> = vec![match at {
        PartAt::Edge(_, span) => Some((lo_signed(span.0), hi(span.1))),
        PartAt::Point(_) => None,
    }];
    // The run the last piece read belongs to: its end parameter and
    // where its station was placed.
    let mut run: Option<(Option<f64>, FaceContainment)> = None;
    let mut read = 0u32;
    while let Some(t) = pieces.pop() {
        read += 1;
        if read > PLACEMENT_PIECES {
            return None;
        }
        let (enc, mid) = match (at, t) {
            (PartAt::Edge(carrier, _), Some((t0, t1))) => (
                match carrier {
                    geom::Curve3::Nurbs(n) => n.span_enclosure(t0, t1)?,
                    _ => carrier.eval(Interval::from_bounds(t0, t1)),
                },
                carrier.eval(Interval::from_f64(geom::mid_param(t0, t1))),
            ),
            (PartAt::Point(p), _) => (*p, *p),
            (PartAt::Edge(..), None) => return None,
        };
        let adjacent = match (run, t) {
            (Some((Some(end), _)), Some((t0, _))) => end == t0,
            _ => false,
        };
        let split = |pieces: &mut Vec<Option<(f64, f64)>>| -> bool {
            let Some((t0, t1)) = t else { return false };
            let tm = geom::mid_param(t0, t1);
            if !(t0 < tm && tm < t1) {
                return false;
            }
            pieces.push(Some((tm, t1)));
            pieces.push(Some((t0, tm)));
            true
        };
        if past_the_band(lo(carrier_distance(surface, &enc)?), band) {
            run = None;
            continue;
        }
        // The piece's reach about its middle, and so its carrier distance
        // from above.
        let spread = [enc.x, enc.y, enc.z]
            .iter()
            .zip([mid.x, mid.y, mid.z])
            .map(|(&e, m)| (hi(e) - lo_signed(m)).max(hi(m) - lo_signed(e)).powi(2))
            .sum::<f64>()
            .sqrt();
        let top = hi(carrier_distance(surface, &mid)?) + spread;
        if top.partial_cmp(&l) != Some(core::cmp::Ordering::Less) {
            run = None;
            if !split(&mut pieces) {
                return None;
            }
            continue;
        }
        let placed = match run {
            Some((_, placed)) if adjacent => placed,
            _ => {
                let foot = surface.chart_point(mid, band).ok()?;
                if foot.singular {
                    return None;
                }
                let uv = (
                    geom::mid_param(lo_signed(foot.uv.x), hi(foot.uv.x)),
                    geom::mid_param(lo_signed(foot.uv.y), hi(foot.uv.y)),
                );
                let station = surface.point_jet(uv.0, uv.1).point;
                if hi(separation(&mid, &station)).partial_cmp(&l) != Some(core::cmp::Ordering::Less)
                {
                    return None;
                }
                match region.station(side_b, index, w, uv)? {
                    p @ (FaceContainment::In | FaceContainment::Out) => p,
                    _ => return None,
                }
            }
        };
        run = Some((t.map(|(_, t1)| t1), placed));
        if placed == FaceContainment::In {
            // The face near the piece is the carrier near it: a foot of
            // its middle within the band refuses; a piece whose carrier
            // distance straddles the band is cut.
            let foot = surface.chart_point(mid, band).ok()?;
            if foot.singular {
                return None;
            }
            let uv = (
                geom::mid_param(lo_signed(foot.uv.x), hi(foot.uv.x)),
                geom::mid_param(lo_signed(foot.uv.y), hi(foot.uv.y)),
            );
            let gap = separation(&mid, &surface.point_jet(uv.0, uv.1).point);
            if !past_the_band(hi(gap), band) {
                return Some(Read::InBand(gap));
            }
            run = None;
            if !split(&mut pieces) {
                return None;
            }
        }
    }
    Some(Read::Clear)
}

/// **The carrier's signed distances and their gradients at `p`**: a
/// carrier with a closed form is the zero set of one function `g` whose
/// magnitude is the distance to it (a cone: of either of two, the double
/// cone's two lines in the point's meridian plane, the distance the
/// lesser magnitude). `None` for any other carrier.
fn signed_forms(
    surface: &geom::Surface<Interval>,
    p: &Point3<Interval>,
) -> Option<Vec<(Interval, geom_core::Vec3<Interval>)>> {
    let around = |frame: &geom::Frame<Interval>| {
        let (o, a) = (frame.origin(), frame.axis_unit().get());
        let w = *p - o;
        let along = w.dot(a);
        let across = w - a * along;
        let rho = across.norm();
        (rho, along, across * (Interval::from_f64(1.0) / rho), a)
    };
    Some(match surface {
        geom::Surface::Plane { frame } => {
            let n = frame.axis_unit().get();
            vec![((*p - frame.origin()).dot(n), n)]
        }
        geom::Surface::Sphere { frame, radius } => {
            let w = *p - frame.origin();
            let r = w.norm();
            vec![(r - radius.get(), w * (Interval::from_f64(1.0) / r))]
        }
        geom::Surface::Cylinder { frame, radius } => {
            let (rho, _, out, _) = around(frame);
            vec![(rho - radius.get(), out)]
        }
        geom::Surface::Torus { frame, ring } => {
            let (rho, h, out, a) = around(frame);
            let off = rho - ring.major_radius();
            let core = (off.powi(2) + h.powi(2)).sqrt();
            vec![(
                core - ring.minor_radius(),
                (out * off + a * h) * (Interval::from_f64(1.0) / core),
            )]
        }
        geom::Surface::Spindle { frame, sheet } => {
            let (rho, h, out, a) = around(frame);
            let off = rho - sheet.major_radius().abs();
            let core = (off.powi(2) + h.powi(2)).sqrt();
            vec![(
                core - sheet.minor_radius(),
                (out * off + a * h) * (Interval::from_f64(1.0) / core),
            )]
        }
        geom::Surface::Cone { frame, half_angle } => {
            let (rho, h, out, a) = around(frame);
            let (sin, cos) = half_angle.sin_cos();
            vec![
                (rho * cos - h * sin, out * cos - a * sin),
                (rho * cos + h * sin, out * cos + a * sin),
            ]
        }
        _ => return None,
    })
}

/// **A piece's distance to the whole carrier from below, by the mean
/// value**: each signed form `g` over the piece lies in
/// `g(c(tm)) + (∇g(box) · c′(T)) (T − tm)`, `box` the piece's enclosure
/// and `T` its parameter range; the distance is the least magnitude over
/// the forms. A piece running along the carrier (an arc concentric with a
/// cone, a line in a parallel plane) reads its distance however long it
/// is, where its box, as thick as it is long once posed, reads none.
/// Zero where it does not certify.
fn off_carrier_along(
    surface: &geom::Surface<Interval>,
    carrier: &geom::Curve3<Interval>,
    (t0, t1): (f64, f64),
    enc: &Point3<Interval>,
) -> f64 {
    let tm = geom::mid_param(t0, t1);
    let d1 = match carrier {
        geom::Curve3::Nurbs(n) => match n.span_deriv(t0, t1) {
            Some(d) => d,
            None => return 0.0,
        },
        _ => carrier.deriv(Interval::from_bounds(t0, t1)),
    };
    let (Some(at_mid), Some(over_box)) = (
        signed_forms(surface, &carrier.eval(Interval::from_f64(tm))),
        signed_forms(surface, enc),
    ) else {
        return 0.0;
    };
    let step = Interval::from_bounds(t0 - tm, t1 - tm);
    let least = at_mid
        .iter()
        .zip(&over_box)
        .map(|((g, _), (_, grad))| {
            let range = *g + grad.dot(d1) * step;
            if !(range.is_certified() && lo_signed(range).is_finite() && hi(range).is_finite()) {
                0.0
            } else if lo_signed(range) > 0.0 {
                lo_signed(range)
            } else if hi(range) < 0.0 {
                -hi(range)
            } else {
                0.0
            }
        })
        .fold(f64::INFINITY, f64::min);
    if least.is_finite() { least } else { 0.0 }
}

/// `h` kept where it is the least distance found yet.
fn keep_least(h: Interval, high: &mut Option<Interval>) {
    if high.is_none_or(|best| hi(h) < hi(best)) {
        *high = Some(h);
    }
}

/// The piece of `carrier` over `t`, enclosed.
fn piece_of(
    carrier: &geom::Curve3<Interval>,
    (t0, t1): (f64, f64),
    surface: &geom::Surface<Interval>,
) -> Piece {
    let enc = match carrier {
        geom::Curve3::Nurbs(n) => n.span_enclosure(t0, t1).unwrap_or_else(|| {
            let line = Interval::from_bounds(f64::NEG_INFINITY, f64::INFINITY);
            Point3::new(line, line, line)
        }),
        _ => carrier.eval(Interval::from_bounds(t0, t1)),
    };
    let floor = match (surface, carrier) {
        (geom::Surface::Plane { frame }, geom::Curve3::Line(_)) => {
            let ends = [t0, t1].map(|t| carrier.eval(Interval::from_f64(t)));
            off_plane(frame, &ends)
        }
        // A circle's height off a plane is `A + B cos θ + C sin θ` exactly
        // (its radial is `u_ref cos θ + v_ref sin θ`), read over the span
        // with the coefficients dotted first: an arc parallel to the plane
        // reads its height however long it is and in any pose.
        (geom::Surface::Plane { frame }, geom::Curve3::Circle(circle)) => {
            use geom::Conic as _;
            // Read off the circle at `θ = 0`: the height there is `A + B`,
            // its first derivative `C`, its second `−B`.
            let n = frame.axis_unit().get();
            let zero = Interval::from_f64(0.0);
            let b = Interval::from_f64(0.0) - circle.second_derivative_at(zero).dot(n);
            let c = circle.derivative_at(zero).dot(n);
            let a = (circle.point_at(zero) - frame.origin()).dot(n) - b;
            let theta = Interval::from_bounds(t0, t1);
            let height = a + b * theta.cos() + c * theta.sin();
            let exact = if lo_signed(height) > 0.0 {
                lo_signed(height)
            } else if hi(height) < 0.0 {
                -hi(height)
            } else {
                0.0
            };
            off_carrier(surface, &enc).max(exact)
        }
        _ => off_carrier(surface, &enc).max(off_carrier_along(surface, carrier, (t0, t1), &enc)),
    };
    Piece {
        t: Some((t0, t1)),
        enc,
        on: carrier.eval(Interval::from_f64(geom::mid_param(t0, t1))),
        floor,
    }
}

/// **How far the points `ends` (or the segment between two of them, or
/// the boxes they enclose) stand off the plane of `frame`, from below**:
/// the least magnitude of their signed heights where every one is
/// certainly on one side, else zero. A segment's height is affine along
/// it, so its least is at an end. A distance to the whole plane is a
/// distance to any part of it from below: it may clear a part of a plane
/// face, never refuse one.
fn off_plane(frame: &geom::Frame<Interval>, ends: &[Point3<Interval>]) -> f64 {
    let (o, n) = (frame.origin(), frame.axis_unit().get());
    let heights: Vec<Interval> = ends.iter().map(|p| (*p - o).dot(n)).collect();
    if heights.iter().all(|h| lo_signed(*h) > 0.0) {
        heights
            .iter()
            .map(|h| lo_signed(*h))
            .fold(f64::INFINITY, f64::min)
    } else if heights.iter().all(|h| hi(*h) < 0.0) {
        heights
            .iter()
            .map(|h| -hi(*h))
            .fold(f64::INFINITY, f64::min)
    } else {
        0.0
    }
}

/// **How many times the wholeness ask halves the face's own window each
/// way** for its witness points, each level halving only the cells its
/// region leaves undecided, every cell decided inside giving its centre
/// station; at most [`WITNESS_CELLS`] undecided cells are carried to the
/// next level, and at most [`WITNESS_TRIES`] stations of a level are
/// read, farthest from what the two faces share first.
const WITNESS_HALVINGS: u32 = 7;

/// The undecided cells the wholeness ask carries to its next level.
const WITNESS_CELLS: usize = 4096;

/// The witnesses of one level the wholeness ask reads.
const WITNESS_TRIES: usize = 16;

/// **How far the part `at` stands from the face of window `face`**,
/// bounded from below over the face's kept cells and from above by
/// points certainly on it ([module docs](self)). `boundary` is that
/// face's boundary by key; `(side_b, index)` the window's place in the
/// region memo.
pub(super) fn distance_to_face<T: geom_brep::ScalarLanes + geom_core::CertifiedBounds>(
    at: &PartAt<'_, Interval>,
    face: (&Window<'_, T>, bool, usize),
    boundary: &Keyed<Interval>,
    region: &mut RegionMemo,
    band: Band,
) -> Read {
    let (w, side_b, index) = face;
    let (from, first) = match at {
        PartAt::Edge(carrier, span) => {
            let t = (lo_signed(span.0), hi(span.1));
            (
                RunFrom::Span(carrier, *span),
                piece_of(carrier, t, &w.surface),
            )
        }
        PartAt::Point(p) => (
            RunFrom::Point(*p),
            Piece {
                t: None,
                enc: *p,
                on: *p,
                floor: off_carrier(&w.surface, p),
            },
        ),
    };
    let targets: Vec<RunPart<'_, Interval>> = boundary.all_parts();
    // The least distance found between a point of the part and a point
    // of the face's boundary, and its enclosure.
    let mut high = None;
    if let Some(mut run) = NearRun::of(from, &targets) {
        // The face's boundary, read to where its own bracket decides: a
        // point of it within the band of the part, or its low end past
        // the band (the boundary is clear, and the surface decides).
        while run.cuts() < RUN_CUTS / 4 {
            let near = run.high().is_some_and(|(h, _)| !past_the_band(hi(h), band));
            if near || past_the_band(lo(run.low().length()), band) || !run.step() {
                break;
            }
        }
        high = run.high().map(|(h, _)| h);
        if let Some(h) = high
            && !past_the_band(hi(h), band)
        {
            return Read::InBand(h);
        }
        // **Beside a trim it is clear of, by placement** ([`by_placement`]):
        // the low end of the part's distance to the trim, which is the
        // whole boundary's where the face has no seam.
        let (trim, seams) = boundary.trim_parts();
        let trim_low = if seams {
            NearRun::of(from, &trim).map(|mut trim_run| {
                while trim_run.cuts() < RUN_CUTS / 4
                    && !past_the_band(lo(trim_run.low().length()), band)
                    && trim_run.step()
                {}
                lo(trim_run.low().length())
            })
        } else {
            Some(lo(run.low().length()))
        };
        if let Some(trim_low) = trim_low
            && past_the_band(trim_low, band)
            && let Some(read) = by_placement(at, face, trim_low, region, band)
        {
            return read;
        }
    }
    let root = Cell::of(w);
    let mut live: Vec<Pair> = Vec::new();
    let place = |cell: Cell,
                 piece: &Piece,
                 floor: f64,
                 region: &mut RegionMemo,
                 high: &mut Option<Interval>,
                 live: &mut Vec<Pair>| {
        match region.ask(side_b, index, w, cell) {
            CellRegion::Outside => return,
            CellRegion::Inside => {
                let (cu, cv) = centre(cell.u, cell.v);
                let toward = w.surface.point_jet(cu, cv).point;
                let on = point_on(at, piece, &toward);
                let (u, v) = nearest_in(&w.surface, cell, &on);
                let station = w.surface.point_jet(u, v).point;
                keep_least(separation(&on, &station), high);
            }
            CellRegion::Undecided => {}
        }
        let low = lo(separation(&piece.enc, &cell.enc))
            .max(piece.floor)
            .max(floor);
        live.push(Pair {
            piece: piece.clone(),
            cell,
            low,
        });
    };
    place(root, &first, 0.0, region, &mut high, &mut live);
    let mut cuts = 0u32;
    loop {
        if let Some(h) = high
            && !past_the_band(hi(h), band)
        {
            return Read::InBand(h);
        }
        let high_at = high.map_or(f64::INFINITY, hi);
        live.retain(|p| p.low < high_at);
        let least = live
            .iter()
            .enumerate()
            .fold(None, |best: Option<(usize, f64)>, (k, p)| match best {
                Some((_, b)) if b <= p.low => best,
                _ => Some((k, p.low)),
            });
        let low = least.map_or(high_at, |(_, l)| l.min(high_at));
        if past_the_band(low, band) {
            return Read::Clear;
        }
        let Some((k, _)) = least else {
            return Read::Undecided;
        };
        if cuts >= RUN_CUTS {
            return Read::Undecided;
        }
        let pair = live.remove(k);
        let piece_wide = pair.piece.t.is_some() && width(&pair.piece.enc) >= width(&pair.cell.enc);
        let cut = match (piece_wide, &pair.piece.t, at) {
            (true, Some((t0, t1)), PartAt::Edge(carrier, _)) => {
                let tm = geom::mid_param(*t0, *t1);
                if !(*t0 < tm && tm < *t1) {
                    false
                } else {
                    for half in [(*t0, tm), (tm, *t1)] {
                        let piece = piece_of(carrier, half, &w.surface);
                        place(pair.cell, &piece, pair.low, region, &mut high, &mut live);
                    }
                    true
                }
            }
            _ => {
                let (u, v) = (pair.cell.u, pair.cell.v);
                let halves = if u.1 - u.0 >= v.1 - v.0 {
                    let m = geom::mid_param(u.0, u.1);
                    (m > u.0 && m < u.1).then_some([((u.0, m), v), ((m, u.1), v)])
                } else {
                    let m = geom::mid_param(v.0, v.1);
                    (m > v.0 && m < v.1).then_some([(u, (v.0, m)), (u, (m, v.1))])
                };
                match halves {
                    Some(halves) => {
                        for (u, v) in halves {
                            let cell = Cell::on(&w.surface, u, v);
                            place(cell, &pair.piece, pair.low, region, &mut high, &mut live);
                        }
                        true
                    }
                    None => false,
                }
            }
        };
        if !cut {
            // At the floor of both: keep it read, cut nothing more.
            return Read::Undecided;
        }
        cuts += 1;
    }
}

/// **Whether the face of `mine` has a point certified more than the band
/// from the face of `other`**: its boundary's vertices and edge middles,
/// then the centre stations of cells of its own window decided
/// [`CellRegion::Inside`] (points certainly on it), found by halving the
/// undecided cells level by level ([`WITNESS_HALVINGS`]), each set tried
/// farthest from what the two share first, each read as a part
/// ([`distance_to_face`]) until one clears. A station of a cell not
/// decided inside is never a witness.
fn a_point_clear_of<T: geom_brep::ScalarLanes + geom_core::CertifiedBounds>(
    mine: (&Keyed<Interval>, &Window<'_, T>, bool, usize),
    shared: &[Point3<Interval>],
    other: (&Window<'_, T>, bool, usize),
    other_keyed: &Keyed<Interval>,
    region: &mut RegionMemo,
    band: Band,
) -> bool {
    let (mine, mine_w, mine_side_b, mine_index) = mine;
    let mid = |p: &Point3<Interval>| p.map(|c| geom::mid_param(lo_signed(c), hi(c)));
    let reach = |p: &Point3<Interval>| {
        let p = mid(p);
        shared
            .iter()
            .map(|q| (p - mid(q)).norm())
            .fold(f64::INFINITY, f64::min)
    };
    let clears = |mut witnesses: Vec<Point3<Interval>>, region: &mut RegionMemo| {
        witnesses.sort_by(|a, b| reach(b).total_cmp(&reach(a)));
        witnesses.into_iter().take(WITNESS_TRIES).any(|p| {
            matches!(
                distance_to_face(&PartAt::Point(p), other, other_keyed, region, band),
                Read::Clear
            )
        })
    };
    // The boundary's vertices and edge middles first.
    let mut boundary: Vec<Point3<Interval>> = mine.vertices.values().copied().collect();
    for part in mine.edges.values() {
        if let Some((carrier, span)) = &part.arc {
            let t = geom::mid_param(lo_signed(span.0), hi(span.1));
            boundary.push(carrier.eval(Interval::from_f64(t)));
        }
    }
    if clears(boundary, region) {
        return true;
    }
    // Then points away from the boundary, which a face whose boundary
    // lies wholly within the band of the other (a disc on a rim it
    // shares) needs: the centre stations of cells of the face's own
    // window its region decides inside, found by halving the cells it
    // leaves undecided, level by level.
    let mut undecided = vec![Cell::of(mine_w)];
    for _ in 0..WITNESS_HALVINGS {
        let mut inside = Vec::new();
        let mut next = Vec::new();
        for c in undecided {
            let (mu, mv) = (geom::mid_param(c.u.0, c.u.1), geom::mid_param(c.v.0, c.v.1));
            for (u, v) in [
                ((c.u.0, mu), (c.v.0, mv)),
                ((mu, c.u.1), (c.v.0, mv)),
                ((c.u.0, mu), (mv, c.v.1)),
                ((mu, c.u.1), (mv, c.v.1)),
            ] {
                let cell = Cell::on(&mine_w.surface, u, v);
                match region.ask(mine_side_b, mine_index, mine_w, cell) {
                    CellRegion::Inside => {
                        let (cu, cv) = centre(cell.u, cell.v);
                        inside.push(mine_w.surface.point_jet(cu, cv).point);
                    }
                    CellRegion::Undecided => next.push(cell),
                    CellRegion::Outside => {}
                }
            }
        }
        if clears(inside, region) {
            return true;
        }
        if next.len() > WITNESS_CELLS {
            return false;
        }
        undecided = next;
    }
    false
}

/// **The two asks of the pair of windows `x` and `y`**, which share `sh`
/// ([module docs](self)): `None` where every part of each clears and
/// each face with no part has a point clear of the other; else the
/// first finding. A part read inside the band is refused as a
/// [`EngineRefusal::Sliver`] naming the shared cell, the part's side and
/// key and the distance found; a reading undecided at its budget, or a
/// face with no part and no point found clear, as
/// [`CellBudget::RunCuts`] on the two faces, which names no part.
pub(super) fn ask<T: geom_brep::ScalarLanes + geom_core::CertifiedBounds>(
    (x, ix): (&Window<'_, T>, usize),
    (y, iy): (&Window<'_, T>, usize),
    sh: &Shared,
    region: &mut RegionMemo,
    band: Band,
) -> Option<EngineRefusal> {
    let shared = sh.cell(&x.boundary)?;
    let (kx, ky) = (Keyed::of(&x.boundary), Keyed::of(&y.boundary));
    let budget = EngineRefusal::Budget {
        stop: CellBudget::RunCuts {
            max_run_cuts: RUN_CUTS,
        },
        a: x.face,
        b: y.face,
    };
    let sides = [
        (&kx, (x, false, ix), (y, true, iy), &ky, Which::First),
        (&ky, (y, true, iy), (x, false, ix), &kx, Which::Second),
    ];
    for (mine, (w, side_b, index), face, theirs, of) in sides {
        let own = (mine, w, side_b, index);
        let parts = mine.parts_beside(theirs);
        if parts.is_empty() {
            let at: Vec<Point3<Interval>> = mine
                .vertices
                .iter()
                .filter(|(v, _)| theirs.vertices.contains_key(v))
                .map(|(_, &p)| p)
                .collect();
            if !a_point_clear_of(own, &at, face, theirs, region, band) {
                return Some(budget);
            }
            continue;
        }
        for (stranger, at) in parts {
            match distance_to_face(&at, face, theirs, region, band) {
                Read::Clear => {}
                Read::InBand(length) => {
                    return Some(EngineRefusal::Sliver {
                        predicate: SELF_INTERSECTION_GAP,
                        a: x.face,
                        b: y.face,
                        near: Some(NearPart {
                            shared,
                            of,
                            stranger,
                            length: (lo(length), hi(length)),
                        }),
                    });
                }
                Read::Undecided => {
                    return Some(budget);
                }
            }
        }
    }
    None
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows {
    use geom::{Curve3, Surface};
    use geom_core::{Interval, Point3, Tol, UnitVec3, Vec3};

    use super::{lo_signed, off_carrier, off_carrier_along, piece_of};

    /// The carriers a floor reads, posed about a generic axis and off the
    /// origin: a plane, a sphere, a cylinder, a cone and a ring torus.
    fn carriers() -> Vec<(&'static str, Surface<f64>)> {
        let o = Point3::new(0.3, -0.2, 0.1);
        let axis = Vec3::new(1.0, 2.0, 3.0);
        let u = Vec3::new(3.0, 0.0, -1.0);
        let frame = || geom::Frame::new(o, axis, u);
        let tol = Tol::witness();
        vec![
            ("plane", Surface::Plane { frame: frame() }),
            (
                "sphere",
                Surface::Sphere {
                    frame: frame(),
                    radius: geom::Radius::fixture(0.7, tol),
                },
            ),
            (
                "cylinder",
                Surface::Cylinder {
                    frame: frame(),
                    radius: geom::Radius::fixture(0.7, tol),
                },
            ),
            (
                "cone",
                Surface::Cone {
                    frame: frame(),
                    half_angle: geom::HalfAngle::fixture(0.4),
                },
            ),
            (
                "torus",
                Surface::Torus {
                    frame: frame(),
                    ring: geom::RingTorus::fixture(1.0, 0.3, tol),
                },
            ),
        ]
    }

    /// The distance from `p` to the whole carrier, in closed form at
    /// `f64` (a cone: the double cone).
    fn distance(surface: &Surface<f64>, p: Point3<f64>) -> f64 {
        let around = |frame: &geom::Frame<f64>| {
            let a = frame.axis_unit().get();
            let w = p - frame.origin();
            let h = w.dot(a);
            ((w - a * h).norm(), h)
        };
        match surface {
            Surface::Plane { frame } => (p - frame.origin()).dot(frame.axis_unit().get()).abs(),
            Surface::Sphere { frame, radius } => ((p - frame.origin()).norm() - radius.get()).abs(),
            Surface::Cylinder { frame, radius } => (around(frame).0 - radius.get()).abs(),
            Surface::Cone { frame, half_angle } => {
                let (rho, h) = around(frame);
                let (s, c) = half_angle.get().sin_cos();
                (rho * c - h * s).abs().min((rho * c + h * s).abs())
            }
            Surface::Torus { frame, ring } => {
                let (rho, h) = around(frame);
                (((rho - ring.major_radius()).powi(2) + h * h).sqrt() - ring.minor_radius()).abs()
            }
            _ => unreachable!(),
        }
    }

    /// The pieces read: chords through each carrier's singular set (the
    /// axis, the centre, the apex and its plane, the torus's spine) and
    /// a spread of segments and arcs about it.
    fn pieces(surface: &Surface<f64>) -> Vec<(Curve3<f64>, (f64, f64))> {
        let frame = match surface {
            Surface::Plane { frame }
            | Surface::Sphere { frame, .. }
            | Surface::Cylinder { frame, .. }
            | Surface::Cone { frame, .. }
            | Surface::Torus { frame, .. } => *frame,
            _ => unreachable!(),
        };
        let (o, a, u) = (frame.origin(), frame.axis_unit().get(), frame.u_ref());
        let v = a.cross(u);
        let mut out = Vec::new();
        let seg = |p: Point3<f64>, q: Point3<f64>| {
            let d = q - p;
            let len = d.norm();
            (
                Curve3::line(p, UnitVec3::squared(d * (1.0 / len))),
                (0.0, len),
            )
        };
        // Through the axis and the centre, across the apex plane, along
        // the axis through the apex, and through the torus's spine.
        out.push(seg(o - u * 0.2 + a * 0.5, o + u * 0.2 + a * 0.5));
        out.push(seg(o - u * 0.3 - v * 0.1, o + u * 0.3 + v * 0.1));
        out.push(seg(o + u * 0.4 - a * 0.3, o + u * 0.4 + a * 0.3));
        out.push(seg(o - a * 0.2, o + a * 0.2));
        out.push(seg(o + u * 0.8 - a * 0.1, o + u * 1.2 + a * 0.1));
        // A spread of segments and arcs.
        let mut x = 0.123_f64;
        let mut next = || {
            x = (x * 3.917 + 0.31).fract();
            2.0 * x - 1.0
        };
        for _ in 0..40 {
            let p = o + u * (1.5 * next()) + v * (1.5 * next()) + a * (1.5 * next());
            let q = p + u * (0.6 * next()) + v * (0.6 * next()) + a * (0.6 * next());
            out.push(seg(p, q));
            let n = Vec3::new(next(), next(), next() + 0.01);
            let (r, span) = (0.2 + 0.4 * (next() + 1.0), 1.0 + next());
            let w = n.cross(Vec3::new(1.0, 0.0, 0.0));
            let circle = Curve3::circle(p, n, geom_core::Size::fixture(r), w);
            let t0 = 3.0 * next();
            out.push((circle, (t0, t0 + 0.1 + span)));
        }
        out
    }

    /// **Every carrier floor is a distance to the carrier from below, its
    /// singular sets included**: over chords through a cylinder's or
    /// cone's axis, a sphere's centre, a cone's apex and apex plane and a
    /// torus's spine, and a spread of posed segments and arcs, each
    /// floor (the box's, the mean value's, a circle's exact height off a
    /// plane) is no more than the piece's sampled least distance to the
    /// carrier, less what the samples' spacing may hide. Read at
    /// `Interval`, where the floors are taken. Red if a floor encloses
    /// a gradient that does not hold on its box (the axis, the centre,
    /// where the cone's two lines are equally near), or reads a
    /// circle's coefficients wrongly.
    #[test]
    fn every_carrier_floor_is_a_distance_from_below_across_its_singular_sets() {
        let mut wrong = Vec::new();
        for (name, surface) in carriers() {
            let lifted = surface.map_scalar(geom_core::lift::Certified);
            for (k, (curve, (t0, t1))) in pieces(&surface).into_iter().enumerate() {
                const N: usize = 4000;
                let step = (t1 - t0) / N as f64;
                let least = (0..=N)
                    .map(|i| distance(&surface, curve.eval(t0 + step * i as f64)))
                    .fold(f64::INFINITY, f64::min);
                let speed = (0..=8)
                    .map(|i| curve.deriv(t0 + (t1 - t0) * i as f64 / 8.0).norm())
                    .fold(0.0_f64, f64::max);
                let slack = 2.0 * speed * step + 1e-12;
                let icurve = curve.map_scalar(geom_core::lift::Certified);
                let enc = icurve.eval(Interval::from_bounds(t0, t1));
                let floors = [
                    ("box", off_carrier(&lifted, &enc)),
                    (
                        "mean value",
                        off_carrier_along(&lifted, &icurve, (t0, t1), &enc),
                    ),
                    ("piece", piece_of(&icurve, (t0, t1), &lifted).floor),
                ];
                for (which, floor) in floors {
                    if floor.is_nan() || floor > least + slack {
                        wrong.push(format!(
                            "{name} piece {k}: {which} floor {floor:e} past the least {least:e}"
                        ));
                    }
                }
                let _ = lo_signed;
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
