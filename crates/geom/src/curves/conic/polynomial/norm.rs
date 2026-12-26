//! **The norm of a conic's heights over a window**: how near and how
//! far the conic comes to a point, or to the centre of a scaled frame,
//! read as distances.
//!
//! The reading is `‖h(θ)‖`, `h = (nᵢ·(P(θ) − o))ᵢ` for two or three
//! rows `nᵢ` the caller names: the conic's own frame for its distance
//! from `o` ([`Position::distance_over`]), or a scaled frame's rows for a
//! scaled radius. Each `hᵢ` is a height, a polynomial of degree one along
//! the conic about the point it stores ([`Position::height`]).
//!
//! A small norm is never read from a square. On each piece of the window
//! the parameter where `‖h‖` is extreme is located on the heights' jets
//! (Newton on `h·h′`), and the reading is a component along the
//! direction `m = h(θ*)/‖h(θ*)‖` there: a height again, so its extent
//! over the piece is read in closed form with its own bound
//! ([`ConicPoly::extent_rounded`]).
//! - **From below**, `‖h‖ ≥ h·m` at every parameter.
//! - **From above**, `‖h‖ ≤ h·m + ‖h⊥‖²/(2·h·m)` where `h·m > 0`, and
//!   `‖h‖ ≤ √(max(h·m)² + max‖h⊥‖²)` everywhere, `h⊥` the components
//!   across `m`.
//!
//! The piece holding the worst end is halved until that end stands
//! within the reading's own rounding of the value at its located
//! parameter, which bounds the extreme from the other side; the halving
//! is capped at [`MOST_HALVINGS`], which bounds work: a reading the cap
//! stops is still a bound, only a looser one (it was reached on pieces
//! that can no longer shrink, `work/curve/the-conic-norms-halving-spins-to-its-cap-on-pieces-that-cannot-shrink.md`).
//! The rows are read as orthonormal where they are a frame ("A unit
//! frame, by its type"), and as given otherwise.

use geom_core::{Bounds, Ends, Point3, Real, Rounded, UnitVec3, Vec3};

use super::{ConicPoly, Position, exact};
use crate::curves::boxes::ArcWindow;

/// The widest piece a window is first cut into: a 32nd of a turn. A
/// bound on work, not precision: the halving below reads every window
/// to its rounding whatever the first cut.
const PIECE_TURN: f64 = core::f64::consts::PI / 16.0;

/// The most pieces a window is first cut into: four turns' at
/// [`PIECE_TURN`]. A wider window is cut into this many, each wider.
// work-bound: unspendable — every piece is read, and a window past four turns has wider ones and a looser bound
const MOST_PIECES: usize = 128;

/// The most halvings one extreme spends past the first cut: a bound on
/// work. A reading stopped by it is still a bound, only a looser one.
// work-bound: cap — the bound stands looser, and a blend's reading made from it can be left unclear
const MOST_HALVINGS: usize = 192;

/// How finely a located parameter is stated: a station of its piece's
/// span, one of this many.
// work-bound: unspendable — no loop: a grid's step
const STATIONS: u64 = 1 << 40;

/// How finely a point direction's component is stated: a station of
/// `[−1, 1]`, one of this many, each exact at `f64`.
// work-bound: unspendable — no loop: a grid's step
const DIRECTION_STATIONS: u64 = 1 << 52;

/// The Newton steps that locate a piece's extreme on the heights' jets.
/// The location is only where the component is read: any parameter of
/// the piece gives a bound.
// work-bound: unspendable — every step runs, and the place where the component is read turns on how many
const NEWTON_STEPS: usize = 4;

/// One piece's reading: its span, the bound on its extreme, the value
/// at its located parameter (which bounds the extreme from the other
/// side), and the reading's own rounding there.
struct Reading<T> {
    span: (T, T),
    at: T,
    bound: T,
    point: T,
    rounding: T,
}

// sole-bounds: selection — the norm of a conic's heights over a window (`norm_over`,
// `distance_over`, `segment_distance_over`): its brackets SELECT which regimes of a segment a
// piece's reach along the line may fall in; a regime enters wherever it may hold, so every
// selection reads a lower bound. The bounds go to the blend's end-face meters (`piece_distance`,
// `SectionFrame::depth` and `outside`, `apart`), whose margins `ring_clearance` and `sure` decide,
// so it inherits their DL5(b) disposition and no other
impl<T: Bounds> Position<T> {
    /// **How near and how far the conic comes to `o` over `window`**:
    /// `(near, far)`, the norm of its heights from `o` along its own
    /// frame ([`Self::norm_over`]).
    #[must_use]
    pub fn distance_over(&self, o: Point3<T>, window: (T, T)) -> (T, T) {
        self.norm_over(o, self.frame_rows(), window)
    }

    /// **The least and the greatest `‖(nᵢ·(P(θ) − o))ᵢ‖` over
    /// `window`** ([module docs](self)), each to the reading's own
    /// rounding, for two or three `rows`.
    ///
    /// # Panics
    ///
    /// Where `K` is neither two nor three.
    #[must_use]
    pub fn norm_over<const K: usize>(
        &self,
        o: Point3<T>,
        rows: [Vec3<T>; K],
        window: (T, T),
    ) -> (T, T) {
        assert!(
            K == 2 || K == 3,
            "Position::norm_over: {K} rows, not two or three"
        );
        let read = Norm::new(self, o, rows);
        (
            least_of(refine(window, &|span| read.least_piece(span), None)),
            read.most(window),
        )
    }

    /// **How near the conic over `window` comes to the segment
    /// `origin + s·dir`, `s` in `span`**, from below. A point's distance
    /// from the segment is its distance from the segment's line where
    /// its foot falls on the segment, and from the nearer end where it
    /// falls past it. So on each piece of the window the reading is the
    /// least of: its distance from the line (the norm of the two heights
    /// across `dir`), where its reach along the line (a height,
    /// [`ConicPoly::extent_rounded`]) meets the span; and its distance
    /// from each end it runs past. The piece holding the least is halved
    /// until that least stands within its rounding of the distance from
    /// the segment at the parameters it was read at, so a piece whose
    /// reach straddles an end is cut until each part reads its own side.
    #[must_use]
    pub fn segment_distance_over(
        &self,
        origin: Point3<T>,
        dir: UnitVec3<T>,
        (sa, sb): (T, T),
        window: (T, T),
    ) -> T {
        let d = dir.get();
        let across = Norm::<T, 3>::across([d.x, d.y, d.z]);
        let row = |c: [T; 3]| Vec3::new(c[0], c[1], c[2]);
        let span = (sa.min(sb), sa.max(sb));
        let segment = Segment {
            position: self,
            origin,
            dir: d,
            beside: Norm::new(self, origin, [row(across[0]), row(across[1])]),
            ends: [span.0, span.1].map(|s| Norm::shifted(self, origin, (d, s), self.frame_rows())),
            along: self.height(origin, d),
            span,
        };
        least_of(refine(window, &|piece| segment.read(piece), None))
    }

    /// The conic's own frame, as rows.
    fn frame_rows(&self) -> [Vec3<T>; 3] {
        [self.u, self.v, self.axis]
    }
}

/// [`Position::segment_distance_over`]'s segment, read along the conic.
struct Segment<'a, T: Real> {
    position: &'a Position<T>,
    origin: Point3<T>,
    dir: Vec3<T>,
    beside: Norm<'a, T, 2>,
    ends: [Norm<'a, T, 3>; 2],
    along: ConicPoly<T>,
    span: (T, T),
}

// sole-bounds: selection — a piece of a segment's distance: the brackets of its reach along the
// line SELECT the regimes it may fall in, each entering wherever it may hold, so every selection
// reads a lower bound; the result goes to `Position::segment_distance_over`, inheriting its
// disposition and no other
impl<T: Bounds> Segment<'_, T> {
    /// The point `p`'s distance from the segment.
    fn from(&self, p: Point3<T>) -> T {
        let (s0, s1) = self.span;
        let s = (p - self.origin).dot(self.dir).max(s0).min(s1);
        ((p - self.origin) - self.dir * s).norm()
    }

    /// **The piece `span` from below**: the least of the regimes its reach
    /// along the line may fall in, each read once; its value the least
    /// distance from the segment at the parameters they were read at.
    ///
    /// Only the line's regime is needed for soundness: a point is never
    /// nearer the segment than its line, so the distance from the line
    /// bounds every piece from below. The end regimes are tightness
    /// only. Where the reach falls wholly past an end, the distance from
    /// that end is the distance from the segment, and it replaces the
    /// line's lesser reading.
    fn read(&self, span: (T, T)) -> Reading<T> {
        let (s0, s1) = self.span;
        let (lo, hi) = self.along.extent_rounded(&ArcWindow::new(span.0, span.1));
        let (lo, hi) = (lo.lower_end(), hi.upper_end());
        let reach = lo.ends().zip(hi.ends()).zip(s0.ends().zip(s1.ends()));
        let reads = reach.map(|((lo, hi), (s0, s1))| {
            let meets = hi.hi() >= s0.lo() && lo.lo() <= s1.hi();
            [
                meets.then(|| self.beside.least_piece(span)),
                (lo.lo() < s0.hi()).then(|| self.ends[0].least_piece(span)),
                (hi.hi() > s1.lo()).then(|| self.ends[1].least_piece(span)),
            ]
        });
        reads
            .into_iter()
            .flatten()
            .flatten()
            .map(|r| Reading {
                point: self.from(self.position.point_at(r.at)),
                ..r
            })
            .reduce(|a, b| Reading {
                span,
                at: a.at,
                bound: a.bound.min(b.bound),
                point: a.point.min(b.point),
                rounding: a.rounding.max(b.rounding),
            })
            // A reach that does not certify falls in no regime: zero from
            // below, carrying its refusal.
            .unwrap_or(Reading {
                span,
                at: span.0,
                bound: lo * T::zero(),
                point: lo * T::zero(),
                rounding: T::zero(),
            })
    }
}

/// The heights a norm is read over, and how to form a component of them:
/// from `o + d·s`, read as heights from `o` less `s·(d·n)`, so a point
/// along a line is never formed and rounded at its coordinates' scale.
struct Norm<'a, T: Real, const K: usize> {
    position: &'a Position<T>,
    o: Point3<T>,
    shift: (Vec3<T>, T),
    rows: [Vec3<T>; K],
    heights: [ConicPoly<T>; K],
}

// sole-bounds: selection — a piece's reading of the norm: the bracket of each candidate start's
// norm SELECTS where Newton starts and the bracket of each coefficient SELECTS the axis a
// perpendicular is crossed from; any start and any axis give a bound, so the selection moves only
// its tightness, and the result goes to `Position`'s norm doors, inheriting their disposition and
// no other
impl<'a, T: Bounds, const K: usize> Norm<'a, T, K> {
    /// The heights of `position` from `o` along `rows`.
    fn new(position: &'a Position<T>, o: Point3<T>, rows: [Vec3<T>; K]) -> Self {
        Self::shifted(position, o, (Vec3::zero(), T::zero()), rows)
    }

    /// The heights of `position` from `o + d·s` along `rows`.
    fn shifted(
        position: &'a Position<T>,
        o: Point3<T>,
        shift: (Vec3<T>, T),
        rows: [Vec3<T>; K],
    ) -> Self {
        Self {
            position,
            o,
            shift,
            rows,
            heights: rows.map(|n| Self::height_of(position, o, shift, n)),
        }
    }

    /// The height along `n` from `o + d·s`: from `o`, less `s·(d·n)`
    /// carried with its rounding.
    fn height_of(
        position: &Position<T>,
        o: Point3<T>,
        (d, s): (Vec3<T>, T),
        n: Vec3<T>,
    ) -> ConicPoly<T> {
        let dot = exact(d.x) * exact(n.x) + exact(d.y) * exact(n.y) + exact(d.z) * exact(n.z);
        position.height(o, n).plus(exact(T::zero() - s) * dot)
    }

    /// [`Self::height_of`] for this norm's point.
    fn height(&self, n: Vec3<T>) -> ConicPoly<T> {
        Self::height_of(self.position, self.o, self.shift, n)
    }

    /// The component `Σ cᵢ·hᵢ`, a height along `Σ cᵢ·nᵢ`.
    fn component(&self, c: [T; K]) -> ConicPoly<T> {
        self.height((0..K).fold(Vec3::zero(), |acc, i| acc + self.rows[i] * c[i]))
    }

    /// The heights' values at `theta`, each with its bound.
    fn values(&self, theta: T) -> [Rounded<T>; K] {
        self.heights.each_ref().map(|h| h.value_at(theta))
    }

    /// **Where in `span` `‖h‖` is stationary near `start`**: Newton on
    /// `g = h·h′`, `g′ = h′·h′ + h·h″`, held into the span. The step is
    /// taken on the jets' middles at `f64` and the parameter stated at
    /// `T` as one of [`STATIONS`] stations of the span ([`Real::station`]):
    /// the reading holds at any parameter, so an enclosure gains nothing
    /// by carrying the steps' width, and a station of the span is one of
    /// its points at every scalar.
    fn locate(&self, (t0, t1): (T, T), start: T) -> T {
        let (lo, hi) = (t0.min(t1), t0.max(t1));
        let middle = |x: T| x.middle().unwrap_or(f64::NAN);
        let (l, width) = (middle(lo), middle(hi) - middle(lo));
        let place = |at: f64| {
            let share = if width > 0.0 {
                ((at - l) / width).clamp(0.0, 1.0)
            } else {
                0.5
            };
            // A share of the span in `[0, 1]` (or not a number, read as the
            // first station), so the station is a whole number it holds.
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                clippy::cast_precision_loss
            )]
            let k = (share * STATIONS as f64).round() as u64;
            T::station(lo, hi, k, STATIONS)
        };
        (0..NEWTON_STEPS).fold(place(middle(start)), |theta, _| {
            let (g, dg) = self.heights.iter().fold((0.0, 0.0), |(g, dg), h| {
                let [v, d1, d2, _] = h.jet_at(theta).map(|j| middle(j.value));
                (g + v * d1, dg + d1.powi(2) + v * d2)
            });
            place(middle(theta) - g * dg / (dg.powi(2) + f64::MIN_POSITIVE))
        })
    }

    /// `‖v‖`'s value, and its lower and upper ends from the bounds.
    fn norm_of(v: &[Rounded<T>; K]) -> (T, T, T) {
        let sum = |f: &dyn Fn(Rounded<T>) -> T| v.iter().fold(T::zero(), |a, x| a + f(*x).powi(2));
        (
            sum(&|x| x.value).sqrt(),
            sum(&|x| x.room()).sqrt(),
            sum(&|x| x.magnitude()).sqrt(),
        )
    }

    /// **The unit direction of `v`**; where `v` is zero, the first
    /// row's (any unit direction bounds `‖h‖` from below by `h·m`).
    fn direction(v: &[Rounded<T>; K]) -> [T; K] {
        let (r, _, _) = Self::norm_of(v);
        let safe = r.max(T::from_f64(f64::MIN_POSITIVE));
        core::array::from_fn(|i| {
            let first = if i == 0 { T::one() } else { T::zero() };
            r.select_le_zero(first, v[i].value / safe)
        })
    }

    /// **A point direction near `v`'s**, for a bound from below: `v`'s
    /// middles over their length at `f64`, each stated at `T` as one of
    /// [`DIRECTION_STATIONS`] stations of `[−1, 1]` ([`Real::station`]),
    /// a point at every scalar; where `v` reads no length, the first
    /// row's. For any fixed `m`, `|h·m| ≤ ‖h‖·‖m‖` (Cauchy–Schwarz), so
    /// the component over `‖m‖` bounds `‖h‖` from below whatever `m` is,
    /// and an enclosure of the direction gains nothing: its width, the
    /// heights' width over their length, would only widen the component.
    fn point_direction(v: &[Rounded<T>; K]) -> [T; K] {
        let middles = v.each_ref().map(|x| x.value.middle().unwrap_or(f64::NAN));
        let r = middles.iter().map(|x| x.powi(2)).sum::<f64>().sqrt();
        core::array::from_fn(|i| {
            let share = if r > 0.0 {
                middles[i] / r
            } else if i == 0 {
                1.0
            } else {
                0.0
            };
            // A share in `[−1, 1]` (or not a number, read as `−1`), so the
            // station is a whole number the span holds.
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                clippy::cast_precision_loss
            )]
            let k =
                (((share.clamp(-1.0, 1.0) + 1.0) * 0.5) * DIRECTION_STATIONS as f64).round() as u64;
            T::station(T::zero() - T::one(), T::one(), k, DIRECTION_STATIONS)
        })
    }

    /// The directions across `m`: one in the plane, two in space.
    fn across(m: [T; K]) -> Vec<[T; K]> {
        if K == 2 {
            vec![core::array::from_fn(|i| {
                if i == 0 { T::zero() - m[1] } else { m[0] }
            })]
        } else {
            // Cross `m` with the axis it leans on least, then with itself.
            let place = |x: T| x.middle().unwrap_or(f64::NAN);
            let least = (0..3)
                .min_by(|&i, &j| place(m[i].abs()).total_cmp(&place(m[j].abs())))
                .unwrap_or(0);
            let e: [T; 3] = core::array::from_fn(|i| if i == least { T::one() } else { T::zero() });
            let cross = |a: [T; 3], b: [T; 3]| {
                [
                    a[1] * b[2] - a[2] * b[1],
                    a[2] * b[0] - a[0] * b[2],
                    a[0] * b[1] - a[1] * b[0],
                ]
            };
            let m3: [T; 3] = core::array::from_fn(|i| m[i]);
            let p = cross(m3, e);
            let len = (p[0].powi(2) + p[1].powi(2) + p[2].powi(2)).sqrt();
            let p = p.map(|x| x / len);
            let q = cross(m3, p);
            [p, q]
                .into_iter()
                .map(|d| core::array::from_fn(|i| d[i]))
                .collect()
        }
    }

    /// **The greatest `‖h‖` over `window`**: the least of the pieces'
    /// bounds from above ([`Self::most_piece`]) and the whole turn's
    /// bound on `‖h‖²` ([`ConicPoly::range_over_turn`] of `Σ hᵢ²`). The
    /// second is exact where `‖h‖` is constant (a circle about the norm's
    /// centre), where every piece's component bound loses `‖h‖·w²/2`
    /// alike; it is a square, but only ever replaces a greater bound from
    /// above, so it decides no small distance.
    fn most(&self, window: (T, T)) -> T {
        let squares = self.heights[1..]
            .iter()
            .fold(self.heights[0].square(), |acc, h| acc.sum(&h.square()));
        let turn = squares.range_over_turn().1.max(T::zero()).sqrt();
        let pieces = most_of(refine(
            window,
            &|span| self.most_piece(span),
            Some(T::zero() - turn),
        ));
        pieces.min(turn)
    }

    /// **`‖h‖` over one piece from below**: the component along the
    /// direction at the located least.
    fn least_piece(&self, span: (T, T)) -> Reading<T> {
        let (t0, t1) = span;
        let theta = self.locate(span, crate::mid_param(t0, t1));
        let v = self.values(theta);
        let (value, _, point) = Self::norm_of(&v);
        let m = Self::point_direction(&v);
        let length = m.iter().fold(T::zero(), |a, x| a + x.powi(2)).sqrt();
        let (lo, _) = self.component(m).extent_rounded(&ArcWindow::new(t0, t1));
        let bound = (lo.lower_end() / length.max(T::from_f64(f64::MIN_POSITIVE))).max(T::zero());
        Reading {
            span,
            at: theta,
            bound,
            point,
            rounding: lo.error + lo.error + (point - value),
        }
    }

    /// **`‖h‖` over one piece from above**: the component along the
    /// direction at the located greatest and the components across it,
    /// negated so [`refine`] reads it from below.
    fn most_piece(&self, span: (T, T)) -> Reading<T> {
        let (t0, t1) = span;
        let window = ArcWindow::new(t0, t1);
        let at = |theta: T| {
            Self::norm_of(&self.values(theta))
                .0
                .middle()
                .unwrap_or(f64::NAN)
        };
        let mid = crate::mid_param(t0, t1);
        let start = [t0, mid, t1]
            .into_iter()
            .max_by(|&a, &b| at(a).total_cmp(&at(b)))
            .unwrap_or(mid);
        let theta = self.locate(span, start);
        let v = self.values(theta);
        let (value, point, _) = Self::norm_of(&v);
        let m = Self::direction(&v);
        let (plo, phi) = self.component(m).extent_rounded(&window);
        let mut rounding = plo.error + phi.error + (value - point);
        let across = Self::across(m).into_iter().fold(T::zero(), |acc, d| {
            let (lo, hi) = self.component(d).extent_rounded(&window);
            rounding = rounding + lo.error + hi.error;
            acc + lo.lower_end().abs().max(hi.upper_end().abs()).powi(2)
        });
        let along = plo.lower_end().abs().max(phi.upper_end().abs());
        let whole = (along.powi(2) + across).sqrt();
        let floor = plo.lower_end();
        let near = phi.upper_end() + across / (floor + floor).max(T::from_f64(f64::MIN_POSITIVE));
        // Read from below as its negation, for `refine`.
        Reading {
            span,
            at: theta,
            bound: T::zero() - floor.select_le_zero(whole, near.min(whole)),
            point: T::zero() - point,
            rounding,
        }
    }
}

/// The least of the pieces' bounds from below.
fn least_of<T: Real>(readings: Vec<Reading<T>>) -> T {
    readings
        .into_iter()
        .map(|r| r.bound)
        .reduce(|a, b| a.min(b))
        .unwrap_or_else(T::zero)
}

/// The greatest of the pieces' bounds from above. A bound from above
/// is read as `−` its value by [`refine`], so its pieces come back so.
fn most_of<T: Real>(readings: Vec<Reading<T>>) -> T {
    T::zero() - least_of(readings)
}

/// **The window cut into [`pieces`], each read by `read` from below;
/// then the piece holding the least bound halved until that bound stands
/// within its rounding of the piece's value at its located parameter**,
/// at most [`MOST_HALVINGS`] times, or until it stands at `enough`, a
/// bound another reading already holds. A bound from above is read from
/// below as its negation (`Norm::most_piece`).
// sole-bounds: selection — the brackets of each piece's bound and value SELECT which piece to halve
// and when to stop; every piece's bound holds whatever was halved, so the least of them does too,
// and it goes to `Position`'s norm doors, inheriting their disposition and no other
fn refine<T: Bounds>(
    window: (T, T),
    read: &dyn Fn((T, T)) -> Reading<T>,
    enough: Option<T>,
) -> Vec<Reading<T>> {
    // A bound that does not certify is the least known: halved first.
    let least = |bound: T| bound.ends().map_or(f64::NEG_INFINITY, Ends::lo);
    let mut readings: Vec<Reading<T>> = pieces(window).map(read).collect();
    for _ in 0..MOST_HALVINGS {
        let Some((at, reading)) = readings
            .iter()
            .enumerate()
            .min_by(|a, b| least(a.1.bound).total_cmp(&least(b.1.bound)))
        else {
            break;
        };
        // The rest of the window cannot beat a bound already held.
        let bound = reading.bound.ends();
        let beaten = bound
            .zip(enough.and_then(Bounds::ends))
            .is_some_and(|(bound, enough)| bound.hi() <= enough.lo());
        let settled = bound
            .zip(reading.point.ends())
            .zip(reading.rounding.ends())
            .is_some_and(|((bound, point), rounding)| point.hi() - bound.lo() <= rounding.hi());
        if beaten || settled {
            break;
        }
        let (t0, t1) = reading.span;
        let mid = crate::mid_param(t0, t1);
        readings.swap_remove(at);
        readings.push(read((t0, mid)));
        readings.push(read((mid, t1)));
    }
    readings
}

/// **`window` cut into equal pieces** of at most [`PIECE_TURN`], or
/// [`MOST_PIECES`] wider ones, each sharing its ends with its
/// neighbours and the last ending at the window's own end. A window
/// whose width does not certify is one piece, so its refusal reaches the
/// reading.
// sole-bounds: selection — the window's width bracket SELECTS how many equal pieces to cut it into,
// a whole number and locally constant; the pieces cover the window whatever the count, and `refine`
// reads each, inheriting nothing from the count but its cost
fn pieces<T: Bounds>((t0, t1): (T, T)) -> impl Iterator<Item = (T, T)> {
    let width = (t1 - t0).abs().ends().map_or(f64::NAN, Ends::hi);
    let count = if width.is_finite() {
        // A whole number from 1 to `MOST_PIECES`, which `usize` holds.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let n = (width / PIECE_TURN).ceil() as usize;
        n.clamp(1, MOST_PIECES)
    } else {
        1
    };
    let at = move |k: usize| {
        if k == count {
            t1
        } else {
            T::station(t0, t1, k, count)
        }
    };
    (0..count).map(move |k| (at(k), at(k + 1)))
}

#[cfg(test)]
mod norm_rows;
