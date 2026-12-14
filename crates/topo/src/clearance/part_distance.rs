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
//! holds the face ([`window_of`](super::window_of)), a cell decided
//! outside holds no point of it, so every point of the face lies in a
//! kept cell, and a kept cell's enclosure holds its points. Cells neither decided are kept,
//! which only lowers the bound. A kept undecided cell of a plane face is
//! also read as the face's part of it, the walk's own reading
//! (`super::part_gap`, over `injective::plane_part_corners`): every point
//! of the face in the cell lies in the convex hull of each of its
//! piece's quadrilaterals' corners, so a gap between a piece's support
//! and the part's along any direction (`super::support_gap`) is a
//! distance to the face's points in the cell from below, and a part with
//! no piece drops the cell. Nothing curved is read as a part. Each piece
//! is also read off the face's whole carrier where it has a closed form
//! (a plane, a sphere, a cylinder, a torus, a spindle sheet's outer side,
//! a cone), a distance to the whole carrier and so to any part of it from
//! below; off a plane a straight piece is read exactly in any pose, where
//! its box is as thick as it is long. The high end is a distance between a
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

use geom::cover::Cover;
use geom_brep::curve_face::carrier_distance::{self, MedialDistance};
use geom_brep::{NearRun, RunFrom, RunPart};
use geom_core::Real as _;

use super::{
    Band, Cell, CellBudget, CellRegion, EngineRefusal, FaceContainment, FaceRead, Interval, Margin,
    NearPart, PartGap, Point3, Regions, SELF_INTERSECTION_GAP, Shared, Sign, Which, separation,
};
use crate::cell_region::centre;
use crate::injective::near_run::{Keyed, PartAt, RUN_CUTS};

/// The least magnitude of an enclosure: zero where it straddles zero.
fn magnitude(x: Interval) -> f64 {
    if lo_signed(x) > 0.0 {
        lo_signed(x)
    } else if hi(x) < 0.0 {
        -hi(x)
    } else {
        0.0
    }
}

/// **The carrier's signed distances at `p`, with their gradients**: the
/// one a plane, a sphere, a cylinder or a ring torus has in closed form
/// (`carrier_distance::distance`, its unit normal the gradient), else a
/// cone's two lines ([`geom::cover::cone_lines`]), the distance the
/// lesser magnitude. `None` for any other carrier.
fn signed_forms(
    surface: &geom::Surface<Interval>,
    p: &Point3<Interval>,
) -> Option<Vec<(Interval, geom_core::Vec3<Interval>)>> {
    carrier_distance::distance(surface, *p)
        .map(|(d, _, n)| vec![(d, n)])
        .or_else(|| geom::cover::cone_lines(surface, p).map(|l| if crate::injective::near_run::mutant("one_nappe") { vec![l[0]] } else { Vec::from(l) }))
}

/// The carrier's reach, from below (`carrier_distance::reach`): a
/// plane's unbounded; `None` where it has none or none above zero.
fn carrier_reach(surface: &geom::Surface<Interval>) -> Option<f64> {
    let r = match carrier_distance::reach(surface)? {
        MedialDistance::Unbounded => f64::INFINITY,
        MedialDistance::Bounded(r) => lo_signed(r),
    };
    let r = if crate::injective::near_run::mutant("reach_inf") { f64::INFINITY } else { r };
    (r > 0.0).then_some(r)
}

/// **How far the region `piece` stands off a carrier at a level, from
/// below** ([`geom::Surface::level_over`]): about each of the level's
/// sites, the piece's nearest less the level's farthest, or the level's
/// nearest less the piece's farthest. Zero where the carrier lies at no
/// level.
fn off_level(surface: &geom::Surface<Interval>, piece: &Cover<Interval>) -> f64 {
    let Some(level) = surface.level_over(piece) else {
        return 0.0;
    };
    level
        .about()
        .iter()
        .map(|site| {
            let (near, far) = piece.range_about(site);
            let (level_near, level_far) = level.range_about(site);
            lo_signed(near - level_far)
                .max(lo_signed(level_near - far))
                .max(0.0)
        })
        .fold(0.0, f64::max)
}

/// **How far the region `piece` stands off a plane, from below**: a
/// plane's distance is affine (`carrier_distance::reach` unbounded), so
/// over the piece it is the distance at `at` plus the piece's support
/// along the normal less `at`'s (a line's ends, an arc's harmonic). Zero
/// for any other carrier.
fn off_flat(
    surface: &geom::Surface<Interval>,
    piece: &Cover<Interval>,
    at: &Point3<Interval>,
) -> f64 {
    let (Some(MedialDistance::Unbounded), Some((d, _, n))) = (
        carrier_distance::reach(surface),
        carrier_distance::distance(surface, *at),
    ) else {
        return 0.0;
    };
    let (down, up) = piece.range_along(n);
    let base = n.x * at.x + n.y * at.y + n.z * at.z;
    let (low, high) = (d + down - base, d + up - base);
    if lo_signed(low) > 0.0 {
        lo_signed(low)
    } else if hi(high) < 0.0 {
        -hi(high)
    } else {
        0.0
    }
}

/// **The box `b`'s distance to the whole carrier, from below**: the
/// least magnitude of its signed forms ([`signed_forms`]), and its range
/// off a carrier at a level ([`off_level`]), the greater. Zero for any
/// other carrier.
fn carrier_floor(surface: &geom::Surface<Interval>, b: &Point3<Interval>) -> f64 {
    let forms = signed_forms(surface, b).map_or(0.0, |forms| {
        forms
            .iter()
            .map(|(g, _)| magnitude(*g))
            .fold(f64::INFINITY, f64::min)
    });
    let level = Cover::points(vec![*b]).map_or(0.0, |point| off_level(surface, &point));
    let f = forms.max(level);
    if crate::injective::near_run::mutant("floor_x2") { 2.0 * f } else { f }
}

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
    /// Its distance from the other face's whole carrier, from below:
    /// zero where no reading holds one.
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
    use crate::injective::near_run::mutant;
    if mutant("band_at_eps") {
        return d > band.zero();
    }
    let d = if mutant("band_top_x2") { 0.5 * d } else if mutant("band_top_half") { 2.0 * d } else { d };
    matches!(
        crate::validate::decide(
            SELF_INTERSECTION_GAP,
            // from_f64: concrete — a bound decided at f64, entered as the value it is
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
        let det = a * c - b.powi(2);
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
        // from_f64: concrete — a parameter place the reading chose, an exact f64
        carrier.eval(Interval::from_f64(t0)).map(mid),
        // from_f64: concrete — a parameter place the reading chose, an exact f64
        carrier.eval(Interval::from_f64(t1)).map(mid),
    );
    let d = b - a;
    let dd = d.dot(d);
    let f = if dd > 0.0 {
        ((toward.map(mid) - a).dot(d) / dd).clamp(0.0, 1.0)
    } else {
        0.5
    };
    // from_f64: concrete — a parameter place the reading chose, an exact f64
    carrier.eval(Interval::from_f64(t0 + (t1 - t0) * f))
}

/// **How many pieces of a part [`by_placement`] reads**: each is one
/// enclosure and one closed-form distance, with a placement only where a
/// run of pieces near the carrier starts.
const PLACEMENT_PIECES: u32 = 1 << 16;

/// **The part read by placement beside a trim it is clear of**
/// (`docs/DESIGN.md` `[topology.tiers]`): `trim_low` is a distance from the part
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
/// a carrier with no closed form or reach here, a quarter of the reach
/// not past the band (the caller holds the trim's share past it), a
/// station on the chart's singular set or not within `L` of the piece,
/// the door answering neither `In` nor `Out`, a window read through a
/// motion, or [`PLACEMENT_PIECES`] read; the cell reading then runs.
fn by_placement(
    at: &PartAt<'_, Interval>,
    w: &FaceRead<'_>,
    trim_low: f64,
    region: &mut Regions<'_>,
    band: Band,
) -> Option<Read> {
    if w.posed {
        return None;
    }
    let surface = w.surface;
    let reach = carrier_reach(surface)?;
    // The caller asks only where `trim_low` is past the band
    // ([`distance_to_face`]); what is left to check is the reach's share.
    if !past_the_band(0.25 * reach, band) && !crate::injective::near_run::mutant("l_band_dropped") {
        return None;
    }
    let l = trim_low.min(0.25 * reach);
    let mut pieces: Vec<Option<(f64, f64)>> = vec![match at {
        PartAt::Edge(_, span) => Some((lo_signed(span.0), hi(span.1))),
        PartAt::Point(_) => None,
    }];
    // The run the last piece read belongs to: its end parameter and
    // where its station was placed.
    let mut run: Option<(Option<f64>, FaceContainment)> = None;
    let mut first: Option<FaceContainment> = None;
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
                // from_f64: concrete — a parameter place the reading chose, an exact f64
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
        if past_the_band(lo(carrier_distance::distance(surface, enc)?.0.abs()), band) {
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
        let top = hi(carrier_distance::distance(surface, mid)?.0.abs()) + spread;
        if top.partial_cmp(&l) != Some(core::cmp::Ordering::Less) {
            run = None;
            if !split(&mut pieces) {
                return None;
            }
            continue;
        }
        let placed = match run {
            Some((_, placed)) if adjacent => placed,
            _ if crate::injective::near_run::mutant("one_station") && first.is_some() => first.unwrap_or(FaceContainment::Out),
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
                let p = match region.station(w, uv)? {
                    p @ (FaceContainment::In | FaceContainment::Out) => p,
                    _ => return None,
                };
                let p = if crate::injective::near_run::mutant("runs_off") { FaceContainment::Out } else if crate::injective::near_run::mutant("trim_dropped") { FaceContainment::In } else { p };
                first.get_or_insert(p);
                p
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
        // from_f64: concrete — a parameter place the reading chose, an exact f64
        signed_forms(surface, &carrier.eval(Interval::from_f64(tm))),
        signed_forms(surface, enc),
    ) else {
        return 0.0;
    };
    let step = Interval::from_bounds(t0 - tm, t1 - tm);
    let least = at_mid
        .iter()
        .zip(&over_box)
        .map(|((g, gm), (_, grad))| {
            let grad = if crate::injective::near_run::mutant("grad_at_mid") { gm } else { grad };
            let range = if crate::injective::near_run::mutant("no_deriv") { *g } else { *g + grad.dot(d1) * step };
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
    // from_f64: concrete — a parameter place the reading chose, an exact f64
    let on = carrier.eval(Interval::from_f64(geom::mid_param(t0, t1)));
    let along = carrier
        .cover_over(geom::cover::ParamWindow::new(
            // from_f64: concrete — a parameter place the reading chose, an exact f64
            Interval::from_f64(t0),
            // from_f64: concrete — a parameter place the reading chose, an exact f64
            Interval::from_f64(t1),
        ))
        .map_or(0.0, |piece| {
            off_level(surface, &piece).max(off_flat(surface, &piece, &on))
        });
    let floor = carrier_floor(surface, &enc)
        .max(along)
        .max(geom::cover::arc_off_cone_or_torus(
            surface,
            carrier,
            (t0, t1),
        ))
        .max(off_carrier_along(surface, carrier, (t0, t1), &enc));
    Piece {
        t: Some((t0, t1)),
        enc,
        on,
        floor,
    }
}

/// **The cells the wholeness ask reads, at most**: the budget of its
/// search for a point away from the face's boundary, spent one cell's
/// region at a time ([`a_point_clear_of`]). Spent with cells above the
/// band's scale still unread, the ask refuses as [`CellBudget::RunCuts`].
const WITNESS_CELLS: u32 = RUN_CUTS;

/// **How far the part `at` stands from the face of window `face`**,
/// bounded from below over the face's kept cells and from above by
/// points certainly on it ([module docs](self)). `boundary` is that
/// face's boundary by key; `(side_b, index)` the window's place in the
/// region memo.
pub(super) fn distance_to_face(
    at: &PartAt<'_, Interval>,
    w: &FaceRead<'_>,
    boundary: &Keyed<Interval>,
    region: &mut Regions<'_>,
    band: Band,
) -> Read {
    let (from, first) = match at {
        PartAt::Edge(carrier, span) => {
            let t = (lo_signed(span.0), hi(span.1));
            (
                RunFrom::Span(carrier, *span),
                piece_of(carrier, t, w.surface),
            )
        }
        PartAt::Point(p) => (
            RunFrom::Point(*p),
            Piece {
                t: None,
                enc: *p,
                on: *p,
                floor: carrier_floor(w.surface, p),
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
        if crate::injective::near_run::mutant("boundary_high_dropped") {
            high = None;
        }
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
            && let Some(read) = by_placement(at, w, trim_low, region, band)
        {
            return read;
        }
    }
    let root = w.root;
    let mut live: Vec<Pair> = Vec::new();
    let place = |cell: Cell,
                 piece: &Piece,
                 floor: f64,
                 region: &mut Regions<'_>,
                 high: &mut Option<Interval>,
                 live: &mut Vec<Pair>| {
        let asked = region.ask(w, cell);
        let asked = match asked {
            CellRegion::Outside if crate::injective::near_run::mutant("outside_kept") || crate::injective::near_run::mutant("trim_dropped") => CellRegion::Undecided,
            CellRegion::Undecided if crate::injective::near_run::mutant("undecided_station") => CellRegion::Inside,
            CellRegion::Undecided if crate::injective::near_run::mutant("undecided_dropped") => CellRegion::Outside,
            r => r,
        };
        let undecided = match asked {
            CellRegion::Outside => return,
            CellRegion::Inside => {
                let (cu, cv) = centre(cell.u, cell.v);
                let toward = w.surface.point_jet(cu, cv).point;
                let on = point_on(at, piece, &toward);
                let (u, v) = nearest_in(w.surface, cell, &on);
                let station = w.surface.point_jet(u, v).point;
                keep_least(separation(&on, &station), high);
                false
            }
            CellRegion::Undecided => true,
        };
        let mut low = lo(separation(&piece.enc, &cell.enc))
            .max(piece.floor)
            .max(floor);
        // An undecided cell of a plane face is read as the face's part of
        // it where the box does not part the pair ([`Regions::part`]):
        // every point of the face in the cell lies in that part, so the
        // gap to it is a distance to the face's points in the cell from
        // below, and a part with no piece holds none of them.
        if undecided && !past_the_band(low, band) {
            match if crate::injective::near_run::mutant("part_unread") { PartGap::Unread } else { region.part(w, cell, piece.enc, band) } {
                PartGap::Vacant => return,
                PartGap::Low(gap) => low = low.max(gap),
                PartGap::Unread => {}
            }
        }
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
                        let piece = piece_of(carrier, half, w.surface);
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
                            let cell = (w.cell_on)(u, v);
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
/// [`CellRegion::Inside`] (points certainly on it), each read as a part
/// ([`distance_to_face`]) until one clears. A station of a cell not
/// decided inside is never a witness.
///
/// **The search is best-first**, from the cells standing farthest from
/// the face's boundary, which holds what the two faces share: a cell's
/// depth is the distance in model space, in metres, from the middle of
/// its enclosure to the nearest of the boundary's samples (its vertices
/// and seven points along each edge that is not a seam), the widest
/// first among equals. A witness has to stand off what is shared by the
/// band, and its cell has to clear the rest of the trim to be decided
/// inside, so the deepest cells are tried first; measured from the
/// shared vertices alone, a cap whose rim is all it shares would be
/// searched along the rim, where no cell is decided inside, before its
/// pole. A cell decided [`CellRegion::Outside`] holds none of the
/// face and is dropped. A cell is halved across its wider side while its
/// enclosure is wider than the band (`past_the_band` of its diameter):
/// an undecided one, and one decided inside whose station did not clear
/// but whose every point may still stand past the band (the station's
/// distance plus the cell's diameter, its every point's distance from
/// above, past the band). The search stops at a station that clears,
/// with no cell above the band's scale left (no point found: the face
/// is read as lying within the band of the other), or at
/// [`WITNESS_CELLS`] cells read; the last two refuse.
fn a_point_clear_of(
    mine: (&Keyed<Interval>, &FaceRead<'_>),
    shared: &[Point3<Interval>],
    other: &FaceRead<'_>,
    other_keyed: &Keyed<Interval>,
    region: &mut Regions<'_>,
    band: Band,
) -> bool {
    let (mine, mine_w) = mine;
    let mid = |p: &Point3<Interval>| p.map(|c| geom::mid_param(lo_signed(c), hi(c)));
    let reach = |p: &Point3<Interval>| {
        let p = mid(p);
        shared
            .iter()
            .map(|q| (p - mid(q)).norm())
            .fold(f64::INFINITY, f64::min)
    };
    let clears = |p: Point3<Interval>, region: &mut Regions<'_>| {
        distance_to_face(&PartAt::Point(p), other, other_keyed, region, band)
    };
    // The boundary's vertices and edge middles first, farthest from what
    // the two share first.
    let mut boundary: Vec<Point3<Interval>> = mine.vertices.values().copied().collect();
    for part in mine.edges.values() {
        if let Some((carrier, span)) = &part.arc {
            let t = geom::mid_param(lo_signed(span.0), hi(span.1));
            // from_f64: concrete — a parameter place the reading chose, an exact f64
            boundary.push(carrier.eval(Interval::from_f64(t)));
        }
    }
    boundary.sort_by(|a, b| reach(b).total_cmp(&reach(a)));
    if boundary
        .into_iter()
        .any(|p| matches!(clears(p, region), Read::Clear))
    {
        return true;
    }
    // Then points away from the boundary, which a face whose boundary
    // lies wholly within the band of the other (a cap on a rim it
    // shares) needs: the centre stations of cells of the face's own
    // window its region decides inside, best-first.
    let mut samples: Vec<Point3<Interval>> = mine.vertices.values().copied().collect();
    for part in mine.edges.values().filter(|part| !part.seam) {
        if let Some((carrier, span)) = &part.arc {
            let (t0, t1) = (lo_signed(span.0), hi(span.1));
            for k in 1..8 {
                let t = t0 + (t1 - t0) * f64::from(k) / 8.0;
                // from_f64: concrete — a parameter place the reading chose, an exact f64
                samples.push(carrier.eval(Interval::from_f64(t)));
            }
        }
    }
    let depth = |p: &Point3<Interval>| {
        let p = mid(p);
        samples
            .iter()
            .map(|q| (p - mid(q)).norm())
            .fold(f64::INFINITY, f64::min)
    };
    let key = |cell: &Cell| (depth(&cell.enc), width(&cell.enc));
    let mut live = vec![(key(&mine_w.root), mine_w.root)];
    let mut read = 0;
    while let Some(k) = live
        .iter()
        .enumerate()
        .max_by(|(_, (a, _)), (_, (b, _))| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)))
        .map(|(k, _)| k)
    {
        if read >= WITNESS_CELLS {
            return false;
        }
        read += 1;
        let (_, cell) = live.swap_remove(k);
        let wide = if crate::injective::near_run::mutant("old_count") {
            let (ru, rv) = (mine_w.root.u, mine_w.root.v);
            cell.u.1 - cell.u.0 > (ru.1 - ru.0) / 128.0 || cell.v.1 - cell.v.0 > (rv.1 - rv.0) / 128.0
        } else {
            past_the_band(width(&cell.enc), band)
        };
        let halve = match region.ask(mine_w, cell) {
            CellRegion::Outside => false,
            CellRegion::Undecided => wide,
            CellRegion::Inside => {
                let (cu, cv) = centre(cell.u, cell.v);
                match clears(mine_w.surface.point_jet(cu, cv).point, region) {
                    Read::Clear => return true,
                    Read::InBand(length) => {
                        wide && past_the_band(hi(length) + width(&cell.enc), band)
                    }
                    Read::Undecided => wide,
                }
            }
        };
        if !halve {
            continue;
        }
        let (u, v) = (cell.u, cell.v);
        let halves = if u.1 - u.0 >= v.1 - v.0 {
            let m = geom::mid_param(u.0, u.1);
            (m > u.0 && m < u.1).then_some([((u.0, m), v), ((m, u.1), v)])
        } else {
            let m = geom::mid_param(v.0, v.1);
            (m > v.0 && m < v.1).then_some([(u, (v.0, m)), (u, (m, v.1))])
        };
        for (u, v) in halves.into_iter().flatten() {
            let cell = (mine_w.cell_on)(u, v);
            live.push((key(&cell), cell));
        }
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
pub(super) fn ask(
    (x, y): (&FaceRead<'_>, &FaceRead<'_>),
    sh: &Shared,
    region: &mut Regions<'_>,
    band: Band,
) -> Option<EngineRefusal> {
    let shared = sh.cell(x.boundary)?;
    let (kx, ky) = (Keyed::of(x.boundary), Keyed::of(y.boundary));
    let budget = EngineRefusal::Budget {
        stop: CellBudget::RunCuts {
            max_run_cuts: RUN_CUTS,
        },
        a: x.face,
        b: y.face,
    };
    let sides = [
        (&kx, x, y, &ky, Which::First),
        (&ky, y, x, &kx, Which::Second),
    ];
    for (n, (mine, w, face, theirs, of)) in sides.into_iter().enumerate() {
        if n == 1 && crate::injective::near_run::mutant("one_side") {
            break;
        }
        let own = (mine, w);
        let parts = mine.parts_beside(theirs);
        if parts.is_empty() {
            if crate::injective::near_run::mutant("wholeness_skipped") {
                continue;
            }
            let at: Vec<Point3<Interval>> = mine
                .vertices
                .iter()
                .filter(|(v, _)| theirs.vertices.contains_key(v))
                .map(|(_, &p)| p)
                .collect();
            let found = a_point_clear_of(own, &at, face, theirs, region, band);
            let found = found != crate::injective::near_run::mutant("wholeness_inverted");
            if !found && !crate::injective::near_run::mutant("budget_none") {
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
                        near: Some(Box::new(NearPart {
                            shared,
                            of,
                            stranger,
                            length: (lo(length), hi(length)),
                        })),
                    });
                }
                Read::Undecided => {
                    if crate::injective::near_run::mutant("budget_none") {
                        continue;
                    }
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

    use super::{carrier_floor, lo_signed, off_carrier_along, piece_of};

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

    /// **Each run of a part is placed on its own** ([`super::by_placement`]):
    /// a segment a metre and a half either side of a ring torus's axis
    /// (`R = 1`, `r = 0.3`), half a band over the top of the tube at both
    /// `x = −1` and `x = 1`, and far from the torus between, so its
    /// pieces near the carrier form two runs. The face's point door is a
    /// fixture that places a station on the face where `x > 0` and off it
    /// where `x < 0`: the first run is off the face, the second on it, half
    /// a band under the part, so the reading refuses in the band. Red if
    /// one station answers for the whole part (the first run's `Out` would
    /// clear it).
    #[test]
    fn each_run_of_a_part_is_placed_on_its_own() {
        use super::super::{Cell, CellRegion, FaceRead, RegionAnswer, RegionAsk, Regions};
        use super::{Read, by_placement};
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let over = 0.5 * band.escalate();
        let torus = Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(1.0, 0.3, tol),
        };
        let lifted = torus.map_scalar(geom_core::lift::Certified);
        let start = Point3::new(-1.5, 0.0, 0.3 + over);
        let part = Curve3::line(start, UnitVec3::squared(Vec3::new(1.0, 0.0, 0.0)))
            .map_scalar(geom_core::lift::Certified);
        let boundary = crate::injective::Boundary::default();
        let w = FaceRead {
            face: crate::FaceKey::default(),
            surface: &lifted,
            boundary: &boundary,
            root: Cell {
                u: (0.0, 1.0),
                v: (0.0, 1.0),
                enc: super::super::enclosure(&lifted, (0.0, 1.0), (0.0, 1.0)),
                capped: false,
            },
            posed: false,
            side_b: true,
            // No cell is read: the reading under test places stations only.
            cell_on: Box::new(|_, _| unreachable!("by_placement reads no cell")),
        };
        let mut read = |of: &FaceRead<'_>, ask: RegionAsk| match ask {
            RegionAsk::Station((u, v)) => {
                let x = of.surface.point_jet(u, v).point.x;
                RegionAnswer::Station(Some(if lo_signed(x) > 0.0 {
                    crate::FaceContainment::In
                } else {
                    crate::FaceContainment::Out
                }))
            }
            RegionAsk::Cell(_) => RegionAnswer::Cell(CellRegion::Undecided),
            RegionAsk::Part(..) => RegionAnswer::Part(super::super::PartGap::Unread),
        };
        let got = by_placement(
            &crate::injective::near_run::PartAt::Edge(
                &part,
                (
                    Interval::from_bounds(0.0, 0.0),
                    Interval::from_bounds(3.0, 3.0),
                ),
            ),
            &w,
            0.5,
            &mut Regions { read: &mut read },
            band,
        );
        assert!(matches!(got, Some(Read::InBand(_))), "{got:?}");
    }

    /// **A lemon's own points stand at no floor**: a spindle sheet's
    /// lemon lies nearer its core circle than its minor radius, so a
    /// floor read as `|d_core − r|` (true of a ring torus and an apple,
    /// whose points stand at `r` from the core) clears a point of the
    /// lemon itself. Points of a lemon (`R = −0.4`, `r = 1`), posed off
    /// the origin, each read a floor within rounding of zero. Red if the
    /// spindle's floor reads the inner side of the tube.
    #[test]
    fn a_lemons_own_points_stand_at_no_floor() {
        let lemon = Surface::Spindle {
            frame: geom::Frame::new(
                Point3::new(0.3, -0.2, 0.1),
                Vec3::new(1.0, 2.0, 3.0),
                Vec3::new(3.0, 0.0, -1.0),
            ),
            sheet: geom::SpindleSheet::fixture(-0.4, 1.0, Tol::witness()),
        };
        let lifted = lemon.map_scalar(geom_core::lift::Certified);
        let mut wrong = Vec::new();
        for i in 0..16 {
            for j in 1..16 {
                let (u, v) = (
                    std::f64::consts::TAU * f64::from(i) / 16.0,
                    -1.0 + 2.0 * f64::from(j) / 16.0,
                );
                let p = lifted.point_jet(u, v).point;
                let floor = carrier_floor(&lifted, &p);
                if floor > 1e-12 {
                    wrong.push(format!("({u}, {v}): floor {floor:e}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }


    /// Review probe (claim 2): every floor at or under the densely sampled
    /// distance to the carrier, at points and boxes on its singular sets,
    /// and on spindle sheets (apple and lemon).
    #[test]
    fn review_probe_floors_at_singular_sets_and_spindles() {
        let tol = Tol::witness();
        let fr = geom::Frame::new(Point3::new(0.3, -0.2, 0.1), Vec3::new(1.0, 2.0, 3.0), Vec3::new(3.0, 0.0, -1.0));
        let (o, a, u) = (fr.origin(), fr.axis_unit().get(), fr.u_ref());
        let v = a.cross(u);
        let mut cases: Vec<(&str, Surface<f64>, (f64, f64), (f64, f64))> = vec![
            ("cylinder", Surface::Cylinder { frame: fr, radius: geom::Radius::fixture(0.7, tol) }, (0.0, std::f64::consts::TAU), (-3.0, 3.0)),
            ("torus", Surface::Torus { frame: fr, ring: geom::RingTorus::fixture(1.0, 0.3, tol) }, (0.0, std::f64::consts::TAU), (0.0, std::f64::consts::TAU)),
            ("sphere", Surface::Sphere { frame: fr, radius: geom::Radius::fixture(0.7, tol) }, (0.0, std::f64::consts::TAU), (-1.5707963, 1.5707963)),
        ];
        for (name, big, small) in [("apple", 0.4, 1.0), ("lemon", -0.4, 1.0)] {
            let s = Surface::Spindle { frame: fr, sheet: geom::SpindleSheet::fixture(big, small, tol) };
            let apex = geom::sheet_apex(geom_core::Interval::from_bounds(big, big), geom_core::Interval::from_bounds(small, small)).v; let apex = super::hi(apex);
            cases.push((name, s, (0.0, std::f64::consts::TAU), (-apex, apex)));
        }
        let mut wrong = Vec::new();
        for (name, s, (u0, u1), (v0, v1)) in cases {
            let n = 600;
            let lifted0 = s.map_scalar(geom_core::lift::Certified);
            let mut pts: Vec<Point3<f64>> = Vec::with_capacity(n * n);
            for i in 0..n {
                for j in 0..=n {
                    let (uu, vv) = (u0 + (u1 - u0) * i as f64 / n as f64, v0 + (v1 - v0) * j as f64 / n as f64);
                    pts.push(lifted0.point_jet(uu, vv).point.map(|c| 0.5 * (lo_signed(c) + super::hi(c))));
                }
            }
            let truth = |p: Point3<f64>| pts.iter().map(|q| (p - *q).norm()).fold(f64::INFINITY, f64::min);
            let lifted = s.map_scalar(geom_core::lift::Certified);
            // points on the axis, the centre, the spine (R = 1 for the torus), and boxes straddling them
            let mut probes: Vec<(Point3<f64>, f64)> = Vec::new();
            for h in [-0.5, -0.2, 0.0, 0.1, 0.35] {
                probes.push((o + a * h, 0.0));
                probes.push((o + a * h, 0.05));
                probes.push((o + a * h + u * 0.4, 0.05));
            }
            for k in 0..8 {
                let t = std::f64::consts::TAU * k as f64 / 8.0;
                let spine = o + (u * t.cos() + v * t.sin()) * 1.0;
                probes.push((spine, 0.0));
                probes.push((spine, 0.02));
                probes.push((o + (u * t.cos() + v * t.sin()) * 0.4, 0.0));
            }
            for (c, r) in probes {
                let b = Point3::new(geom_core::Interval::from_bounds(c.x - r, c.x + r), geom_core::Interval::from_bounds(c.y - r, c.y + r), geom_core::Interval::from_bounds(c.z - r, c.z + r));
                let floor = carrier_floor(&lifted, &b);
                // the box's least true distance is at least the centre's less the box's half-diagonal
                let least = (truth(c) - r * 3f64.sqrt()).max(0.0);
                let slack = 2.0 * 0.7 * std::f64::consts::TAU / n as f64 + 1e-9;
                if floor.is_nan() || floor > truth(c) + slack {
                    wrong.push(format!("{name}: box at {c:?} ±{r}: floor {floor:e}, centre's distance {:e} (box's least ≥ {least:e})", truth(c)));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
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
                    ("box", carrier_floor(&lifted, &enc)),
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
