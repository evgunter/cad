//! **The spiric × plane door** ([`super::Door::SpiricPlane`]): a spiric
//! span against a plane, by its *section reduction* (C5's curve × face
//! paragraph, `crates/geom-brep/README.md`).
//!
//! A spiric span is an arc of one oval of its torus `T` cut by its own
//! plane `P`. A plane `Q` not parallel to `P` meets it only on the line
//! `L = P ∩ Q`, and a point of `L` is on the oval where it is on `T` and
//! on the oval's side of the axis's projection on `P`. The pose
//! ([`super::pose()`]) excludes `Lies` and reads `L` in `P`'s own frame,
//! so `L` lies in `P` to a rounding at any tilt and stands off the exact
//! line by no more than the planes' own conditioning, `1/tilt`.
//!
//! The door reads `L` against `T` by the line × torus door's ladder
//! ([`super::line_quadric::line_torus_roots`]). It keeps each root on the
//! oval's side (`SpiricOvalRead::Side`, the root's offset along
//! `m = axis × û` from the axis's projection), and names each kept root by
//! the spiric's own parameter, within half a turn of the span's middle.
//! A count the band cannot hold refuses: the count read again on the
//! lines of `P` the band's escalation off `Q` either way, a graze of `L`
//! on either oval, which the ladder reads whole, and an oval no line
//! meets lying inside the band.
//!
//! Those two lines are `P ∩ (Q ± escalate·n̂)`: `L` moved `escalate/s`
//! across itself in `P`, `s` the planes' tilt sine, since a move `d`
//! across `L` in `P` is a height `d·s` off `Q`. The oval is convex: with
//! `ρ = R + r·cos v` and `y² = ρ² − offset²`, its curvature has the sign
//! of `ρ·y² + offset²·r·cos v·sin² v`, and where `cos v < 0`,
//! `ρ − |offset| > r·(1 + cos v)` gives
//! `ρ·y² > 2·offset²·r·(1 + cos v) ≥ offset²·r·|cos v|·sin² v`. So a line
//! of `P` meets it twice or not at all, and its height off `Q` has one
//! extreme each way. Where exactly one extreme lies within the escalation
//! of zero, a miss or a dip through `Q`, the count on one of the two
//! lines differs, or that line grazes the oval. Where both lie past it,
//! on either side of `Q`, every count is two. Where every count is none,
//! the oval lies wholly between two neighbouring lines or past both outer
//! ones, and any one of its points decides which (the door reads the
//! span's middle; the choice carries nothing): its distance across `L`
//! read against `escalate/s` (`SpiricOvalRead::InBand`). Between them,
//! every height of the oval off `Q` lies within the escalation, and the
//! reading refuses. So no meeting is answered for an oval with a height
//! off `Q` under the escalation, at any tilt the door reads.
//!
//! That reading in its zero band would put the point, so the oval, within
//! the band's zero of a moved line it does not meet: a graze of that
//! line, whose quartic has a near-double root the ladder reads in its own
//! band (`depressed_quartic_roots`, as wide as `√(K·ε·lever)` in root
//! separation), so the ladder has refused before. Posed to leave a moved
//! line just short of the oval's extreme across 1726 leans, the ladder
//! certified a miss only where the oval stopped 7e-9 or more short of it,
//! past the zero band; the arm refuses all the same.
//!
//! A meeting is answered where the spiric's own point at it lies on `Q`
//! (`SpiricOvalRead::OnPlane`): its distance across `L` times `s`. The
//! ladder certifies its roots on the torus, and near a graze a root's place
//! is known only to about the square root of that, so the oval's point at it
//! can stand off `L`: on a thin tube by some ten times the least band's zero.
//! Such a root is moved onto `Q` along the oval, and refuses where the band
//! does not hold it there (`on_the_plane`).
//!
//! `s` is the line's own `√(α² + β²)`, the `|û × n̂|` of the pose's
//! parallel rung to a rounding. That rung has `|û × n̂|` times the radius
//! of the span's cover ball past the band, so the move is under that
//! radius to a rounding at any lean.
//!
//! The ovals stand at least `√((R − r)² − offset²)` from the axis's
//! projection, past the band wherever the regime is (the pose's rung),
//! and `L` and its roots lie in `P` to a rounding, so the side decision is
//! never near a root.

use geom_core::k_stats::{self, decide};
use geom_core::{Band, Decide, Margin, Point3, Sign, Vec3};

use super::line_quadric::line_torus_roots;
use crate::curve_pair::{MeetFault, Span};
use crate::roots::{RootRefusal, Roots, Unsettled};

geom_core::decisions! {
    /// Where a line crosses a spiric's oval.
    pub enum SpiricOvalRead {
        /// Which side of the oval a root lies on.
        Side,
        /// An oval no line meets stands past the band.
        InBand,
        /// A meeting's height off the plane.
        OnPlane,
        /// Which way the oval climbs off the plane at a meeting.
        Climb,
    }
}

/// **The spiric × plane method**: the span's parameters at which `line`
/// (the pose's `P ∩ Q`, with `across` its unit square to it in `P` and
/// `sine` the planes' tilt sine) meets its oval, each within half a turn
/// of the span's middle.
///
/// The oval's meetings with the line, and with the lines of `P` the
/// band's escalation off `Q` either way (the line moved `escalate/sine`
/// across itself): where the count on either differs (one extreme of the
/// oval's height off `Q` within the escalation of zero: a graze, a near
/// miss or a shallow dip), or where no line meets the oval and a point of
/// it (the span's middle, any point serving) lies between the line and a
/// moved one (the whole oval within the escalation of `Q`), the reading
/// refuses as a tangency rather than answer a count the band cannot hold.
/// Where the count holds, each meeting's point of the oval is read on `Q`
/// before it is answered, and moved onto it where it stands off.
///
/// Each refusal is the whole span's: a count the shifted lines do not
/// keep, or an oval no line meets inside the band
/// ([`Unsettled::Tangency`]), one the ladder does not certify (a graze of
/// either oval), a ladder rung, a root's side, the oval's side of a
/// moved line or a meeting's height off `Q` in band, or a meeting off `Q`
/// ([`Unsettled::Meter`]).
///
/// # Errors
///
/// A kernel fault's readings: a carrier not a spiric, or readings that
/// contradict.
pub(super) fn spiric_plane_method<T: Decide>(
    span: &Span<'_, T>,
    (line, across, sine): (geom::Line<T>, Vec3<T>, T),
    band: Band,
) -> Result<super::cross::Walked<T>, &'static str> {
    use super::cross::Walked;
    match spiric_roots(span, (line, across, sine), band) {
        Ok(found) => Ok(Walked::closed(found)),
        Err(MeetFault::Contradiction { readings }) => Err(readings),
        Err(MeetFault::Desync) => {
            Err("the spiric × plane method was handed a carrier that is not a spiric")
        }
        Err(why) => Ok(Walked::whole(span.params(), why)),
    }
}

/// [`spiric_plane_method`]'s reading.
fn spiric_roots<T: Decide>(
    span: &Span<'_, T>,
    (line, across, sine): (geom::Line<T>, Vec3<T>, T),
    band: Band,
) -> Result<Vec<T>, MeetFault> {
    let found = on_the_oval(span, line, band)?;
    let shift = band.escalate_width().at::<T>() / sine;
    for shift in [shift, T::zero() - shift] {
        let moved = geom::Line {
            origin: line.origin + across * shift,
            dir: line.dir,
        };
        if on_the_oval(span, moved, band)?.len() != found.len() {
            return Err(MeetFault::Unsettled(Unsettled::Tangency));
        }
    }
    let (t0, t1) = span.params();
    let mid = geom::mid_param(t0, t1);
    // No line meets the convex oval: it lies wholly on one side of each,
    // and any point's side of the moved lines is the whole oval's.
    if found.is_empty() {
        let across_line = (span.carrier().eval(mid) - line.origin).dot(across);
        match decide(
            SpiricOvalRead::InBand,
            Margin::of(across_line.abs() - shift),
            band,
        )
        .map_err(|e| MeetFault::Escalated(e.erased()))?
        {
            Sign::Positive => {}
            Sign::Zero | Sign::Negative => return Err(MeetFault::Unsettled(Unsettled::Tangency)),
        }
    }
    let at = found
        .into_iter()
        .map(|y| param_of(span, y, mid))
        .collect::<Result<Vec<_>, _>>()?;
    on_the_plane(span, at, mid, (line, across, sine), band)
}

/// **The meetings `at` as the plane `Q` holds them**: each where its own point
/// of the oval is in the band's zero of `Q` (`SpiricOvalRead::OnPlane`), and
/// otherwise a Newton step on, read there.
///
/// The step keeps to its root. The oval is convex, so its height off `Q` rises
/// over one arc of it and falls over the other, and `Q` crosses each once: a
/// step whose two ends climb one way (`SpiricOvalRead::Climb`) stays on its arc,
/// and two meetings that climb opposite ways are two. Near a graze, where the
/// arcs meet, the count has refused before (`spiric_roots`), and a climb read
/// level refuses here. The span's ends take no part: the oval is read whole, each
/// meeting within half a turn of `mid`, and is placed on the span after.
///
/// # Errors
///
/// A height in band after the step or decided off, and a climb that does not
/// decide, or that puts both meetings on one arc.
fn on_the_plane<T: Decide>(
    span: &Span<'_, T>,
    at: Vec<T>,
    mid: T,
    (line, across, sine): (geom::Line<T>, Vec3<T>, T),
    band: Band,
) -> Result<Vec<T>, MeetFault> {
    let height = |t: T| (span.carrier().eval(t) - line.origin).dot(across) * sine;
    let slope = |t: T| span.carrier().deriv(t).dot(across) * sine;
    let read = |t: T| decide(SpiricOvalRead::OnPlane, Margin::of(height(t)), band);
    let climb = |t: T| match decide(
        SpiricOvalRead::Climb,
        Margin::sign_of(slope(t)),
        Band::enclosure_sign(),
    ) {
        Ok(way @ (Sign::Positive | Sign::Negative)) => Ok(way),
        Ok(Sign::Zero) | Err(_) => Err(MeetFault::Unsettled(Unsettled::Tangency)),
    };
    let held = |t: &T| {
        let (read, _) = k_stats::Wanting::reading(
            "a root off the plane is moved onto it, and read again there",
            || read(*t),
        );
        matches!(read, Ok(Sign::Zero))
    };
    if at.iter().all(held) {
        return Ok(at);
    }
    let mut ways = Vec::with_capacity(at.len());
    let mut moved = Vec::with_capacity(at.len());
    for t in at {
        let way = climb(t)?;
        let to = if held(&t) {
            t
        } else {
            // From the middle of `t`'s box, over the slope across all of it: the
            // step narrows an enclosure as it moves a value.
            // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a place:
            // the step may start anywhere in the box, and what it comes to is read again.
            let middle = T::from_f64(geom_core::interval::middle_of(t));
            middle - height(middle) / slope(t)
        };
        if climb(to)? != way || ways.contains(&way) {
            return Err(MeetFault::Unsettled(Unsettled::Tangency));
        }
        match read(to).map_err(|e| MeetFault::Escalated(e.erased()))? {
            Sign::Zero => {}
            Sign::Positive | Sign::Negative => {
                return Err(MeetFault::Unsettled(Unsettled::Meter {
                    row: SpiricOvalRead::OnPlane.erased(),
                }));
            }
        }
        ways.push(way);
        // The step can pass the seam half a turn from the span's middle.
        let near = |t: T| span.carrier().period().map_or(t, |turn| turn.near(t, mid));
        moved.push(near(to));
    }
    Ok(moved)
}

/// **Where `line`, a line of the span's own plane, meets the span's oval**:
/// its roots against the torus, each decided on the oval's side of the
/// axis's projection (`SpiricOvalRead::Side`). The line lies in the
/// plane, so a root's offset along `m = â × û` from the axis's projection
/// is its distance from that projection, and the ovals stand at least
/// `√((R − r)² − offset²)` from it, past the band wherever the regime is:
/// every root is placed on one oval, and a side in band is a contradiction.
fn on_the_oval<T: Decide>(
    span: &Span<'_, T>,
    line: geom::Line<T>,
    band: Band,
) -> Result<Vec<Point3<T>>, MeetFault> {
    let &geom::Curve3::Spiric { frame, ring, .. } = span.carrier() else {
        return Err(MeetFault::Desync);
    };
    let major_radius = ring.major_radius();
    let minor_radius = ring.minor_radius();
    let (center, axis) = (frame.origin(), frame.axis());
    let m = axis.cross(frame.u_ref());
    let found = line_torus_roots(
        line,
        geom::Line {
            origin: center,
            dir: frame.axis_unit(),
        },
        major_radius,
        minor_radius,
        band,
    )
    .map_err(|refusal| match refusal {
        RootRefusal::Unsettled(why) => MeetFault::Unsettled(why),
        RootRefusal::Escalated(diag) | RootRefusal::Touch(diag) => MeetFault::Escalated(diag),
        RootRefusal::Fault(fault) => MeetFault::Contradiction {
            readings: fault.readings(),
        },
    })?;
    let ts = match found {
        Roots::Certified(found) => found.roots().to_vec(),
        Roots::Miss => Vec::new(),
    };
    let mut out = Vec::new();
    for t in ts {
        let y = line.origin + line.dir.get() * t;
        // question-mark: not-a-search — every root is kept or dropped by its own side.
        match decide(SpiricOvalRead::Side, Margin::of((y - center).dot(m)), band)
            .map_err(|e| MeetFault::Escalated(e.erased()))?
        {
            Sign::Positive => out.push(y),
            Sign::Negative => {}
            Sign::Zero => {
                return Err(MeetFault::Contradiction {
                    readings: "a root of the line on the torus at the axis's projection on the \
                               spiric's plane, which the two-oval regime keeps clear of the ovals",
                });
            }
        }
    }
    Ok(out)
}

/// The span's parameter at `y`, a point of its oval, within half a turn
/// of `mid`: the carrier's own reading, which a spiric gives at every
/// point, so none is a fault.
fn param_of<T: Decide>(span: &Span<'_, T>, y: Point3<T>, mid: T) -> Result<T, MeetFault> {
    span.carrier()
        .param_near(y, mid)
        .ok_or(MeetFault::Contradiction {
            readings: "a spiric carrier read no parameter at a point of its oval",
        })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use core::f64::consts::{FRAC_PI_2, PI};
    use geom::{Curve3, Frame, Surface};
    use geom_core::{Band, Point3, Vec3};

    use crate::curve_face::{CrossWhy, Pose, PoseRefusal, cross};
    use crate::curve_pair::{MeetFault, Span};
    use crate::roots::Unsettled;

    const R: f64 = 5.0;
    const MINOR: f64 = 1.5;
    const OFFSET: f64 = 1.0;
    /// The span every row reads: most of a turn, its ends clear of every
    /// root a row's plane has.
    const SPAN: (f64, f64) = (-3.0, 3.0);

    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// The oval of the torus `(R, r)` about `z` cut by `x = OFFSET`, on the
    /// `+y` side.
    fn oval() -> Curve3<f64> {
        Curve3::spiric(
            Point3::origin(),
            Vec3::unit_z(),
            Vec3::unit_x(),
            geom::RingTorus::fixture(R, MINOR, geom_core::Tol::witness()),
            OFFSET,
            band(),
        )
        .unwrap()
    }

    fn plane(origin: Point3<f64>, normal: Vec3<f64>) -> Surface<f64> {
        let normal = normal.normalize();
        let seed = if normal.x.abs() < 0.9 {
            Vec3::unit_x()
        } else {
            Vec3::unit_y()
        };
        let u_ref = (seed - normal * seed.dot(normal)).normalize();
        Surface::Plane {
            frame: Frame::new(origin, normal, u_ref),
        }
    }

    /// The oracle: the span's sign changes of the oval's height above the
    /// plane on a fine sampling, each bisected to the bottom.
    fn oracle(curve: &Curve3<f64>, origin: Point3<f64>, normal: Vec3<f64>) -> Vec<f64> {
        let normal = normal.normalize();
        let f = |v: f64| (curve.eval(v) - origin).dot(normal);
        let n = 20_000;
        let at = |i: i32| SPAN.0 + (SPAN.1 - SPAN.0) * f64::from(i) / f64::from(n);
        (0..n)
            .filter_map(|i| sign_change(&f, at(i), at(i + 1)))
            .collect()
    }

    /// `f`'s sign change in `(a, b)` bisected to the bottom, where its
    /// signs at the two ends differ.
    fn sign_change(f: &impl Fn(f64) -> f64, mut a: f64, mut b: f64) -> Option<f64> {
        if f(a).signum() == f(b).signum() {
            return None;
        }
        for _ in 0..80 {
            let m = 0.5 * (a + b);
            if f(m).signum() == f(a).signum() {
                a = m;
            } else {
                b = m;
            }
        }
        Some(0.5 * (a + b))
    }

    /// The door's meetings' parameters, ascending, against the oracle's.
    fn meets_as_oracle(
        label: &str,
        (origin, normal): (Point3<f64>, Vec3<f64>),
        count: usize,
    ) -> Pose<f64> {
        let curve = oval();
        let got = cross(&Span::new(&curve, SPAN), &plane(origin, normal), band())
            .unwrap_or_else(|refusal| panic!("{label}: refused {refusal:?}"));
        let ts: Vec<f64> = got
            .meetings
            .iter()
            .map(|m| match m.on_span {
                crate::curve_face::OnSpan::Inside => m.place.value(),
                crate::curve_face::OnSpan::End(end)
                | crate::curve_face::OnSpan::Joined { end, .. } => {
                    panic!("{label}: a root at {end:?}")
                }
            })
            .collect();
        let want = oracle(&curve, origin, normal);
        assert_eq!(
            want.len(),
            count,
            "{label}: the oracle's own count {want:?}"
        );
        assert_eq!(
            ts.len(),
            want.len(),
            "{label}: door {ts:?}, oracle {want:?}"
        );
        for (t, w) in ts.iter().zip(&want) {
            assert!(
                (t - w).abs() < 1e-7,
                "{label}: door {ts:?}, oracle {want:?}"
            );
            let p = curve.eval(*t);
            let off = (p - origin).dot(normal.normalize());
            assert!(
                off.abs() < 1e-9,
                "{label}: the meeting at {t} is {off} off the plane"
            );
        }
        got.pose
    }

    /// **Isolated**: planes across the oval, their line parallel to the
    /// axis, oblique, and square to it across both ovals (four roots on
    /// the torus, two on this oval), each read as the oracle reads it.
    #[test]
    fn a_plane_across_the_oval_meets_it_where_the_oracle_does() {
        for (label, origin, normal, count) in [
            ("y = 5", Point3::new(0.0, 5.0, 0.0), Vec3::unit_y(), 2),
            (
                "oblique",
                Point3::new(0.0, 5.0, 0.3),
                Vec3::new(0.2, 0.6, 0.8),
                2,
            ),
            (
                "shallow",
                Point3::new(3.0, 4.0, 0.5),
                Vec3::new(0.3, -0.1, 1.0),
                2,
            ),
            (
                "z = 0.5, across both ovals",
                Point3::new(0.0, 0.0, 0.5),
                Vec3::unit_z(),
                2,
            ),
        ] {
            let pose = meets_as_oracle(label, (origin, normal), count);
            assert!(matches!(pose, Pose::Isolated(_)), "{label}: {pose:?}");
        }
    }

    /// **The oval's side**: the line `P ∩ Q` meets the torus on the
    /// other oval, across the axis's projection, at roots that are no
    /// meeting of this one. Each plane passes through the span's cover ball,
    /// so that the section is not shown clear by it: across the mirror
    /// oval's middle, and over both ovals.
    #[test]
    fn a_line_across_the_mirror_oval_alone_meets_none_of_this_one() {
        let (centre, radius) = ball();
        let past = 0.5 * (farthest() + radius);
        let mirror = Point3::new(0.0, -centre.y, 0.0);
        let pose = meets_as_oracle(
            "the mirror's middle",
            (mirror, leaning(0.5 * past / centre.y)),
            0,
        );
        assert!(
            matches!(pose, Pose::Isolated(_)),
            "the mirror's middle: {pose:?}"
        );
        let over = Point3::new(0.0, 0.0, 0.5 * (MINOR + radius));
        let pose = meets_as_oracle("past the tube", (over, Vec3::unit_z()), 0);
        assert!(matches!(pose, Pose::Isolated(_)), "past the tube: {pose:?}");
    }

    /// **A plane clear of the section's ball is apart, whatever its line does
    /// elsewhere**: across the mirror oval, and grazing it, where the method
    /// refuses the line.
    #[test]
    fn a_plane_clear_of_the_oval_is_apart_whatever_the_mirror_reads() {
        for y in [-5.0, -((R + MINOR).powi(2) - OFFSET.powi(2)).sqrt()] {
            let pose = meets_as_oracle("clear", (Point3::new(0.0, y, 0.0), Vec3::unit_y()), 0);
            assert!(matches!(pose, Pose::Apart), "y = {y}: {pose:?}");
        }
    }

    /// **Lies and Apart**: the spiric's own plane in either sense, and a
    /// parallel plane off it, read by the tilt and then the offset.
    #[test]
    fn a_plane_parallel_to_the_spirics_lies_or_stands_apart() {
        let curve = oval();
        let read = |origin, normal| {
            cross(&Span::new(&curve, SPAN), &plane(origin, normal), band())
                .unwrap()
                .pose
        };
        for normal in [Vec3::unit_x(), -Vec3::unit_x()] {
            let got = read(Point3::new(OFFSET, 3.0, -2.0), normal);
            assert!(
                matches!(got, Pose::Lies(_)),
                "its own plane {normal:?}: {got:?}"
            );
        }
        let got = read(Point3::new(OFFSET + 0.5, 0.0, 0.0), Vec3::unit_x());
        assert!(
            matches!(got, Pose::Apart),
            "a parallel plane off it: {got:?}"
        );
        // A tilt whose lever over the span reads in the zero band is the
        // parallel arm's: off it by more, apart.
        let got = read(
            Point3::new(OFFSET + 0.5, 0.0, 0.0),
            Vec3::new(1.0, 1e-12, 0.0),
        );
        assert!(
            matches!(got, Pose::Apart),
            "a tilt in the zero band, off it: {got:?}"
        );
    }

    /// The span's cover ball.
    fn ball() -> (Point3<f64>, f64) {
        oval()
            .cover_over(geom::cover::ParamWindow::new(SPAN.0, SPAN.1))
            .unwrap()
            .ball()
    }

    /// Its radius: the parallel rung's lever.
    fn lever() -> f64 {
        ball().1
    }

    /// How far the oval reaches from its ball's centre.
    fn farthest() -> f64 {
        let (centre, _) = ball();
        let off = |v: f64| (oval_at((R, MINOR, OFFSET), v) - centre).norm();
        turn_extremes(off).into_iter().map(off).fold(0.0, f64::max)
    }

    /// The unit normal of a plane whose trace on the oval's plane climbs
    /// toward it by the sine `s`.
    fn leaning(s: f64) -> Vec3<f64> {
        Vec3::new(0.0, -s, (1.0 - s * s).sqrt())
    }

    /// **A tilt in the parallel rung's gap**: levered over the span to
    /// between the band's zero and its escalation. Clear of the plane by
    /// more than that, apart; through it, the tilt escalates on its rung,
    /// never a definite class.
    #[test]
    fn a_tilt_in_the_parallel_gap_is_apart_only_where_the_plane_clears() {
        let curve = oval();
        let tilt = 0.5 * (band().zero() + band().escalate()) / lever();
        let normal = Vec3::new(1.0, tilt, 0.0);
        let read = |origin| cross(&Span::new(&curve, SPAN), &plane(origin, normal), band());
        let clear = read(Point3::new(OFFSET + 0.5, 0.0, 0.0));
        assert!(
            matches!(clear, Ok(ref c) if matches!(c.pose, Pose::Apart)),
            "clear of the plane: {clear:?}"
        );
        let through = read(Point3::new(OFFSET, 0.0, 0.0));
        let Err(refusal) = through else {
            panic!("through the plane: {through:?}");
        };
        assert!(
            matches!(
                refusal.windows[..],
                [crate::curve_face::Undecided {
                    why: CrossWhy::Pose(PoseRefusal::InBand {
                        rung: crate::curve_face::PoseRung::PlaneParallel,
                        ..
                    }),
                    ..
                }]
            ),
            "through the plane: {refusal:?}"
        );
    }

    /// The oracle's count and the door's on one plane: `Ok(None)` where
    /// the door refused, `Ok(Some(n))` where it answered `n` meetings, as
    /// many as the oracle's, each with its height off the plane in the
    /// band's zero and the oracle's sign change within a hundred times the
    /// band's escalation of it along the oval; `Err` naming what is wrong.
    fn read_against_oracle(
        origin: Point3<f64>,
        normal: Vec3<f64>,
    ) -> Result<Option<usize>, String> {
        read_against(&oracle(&oval(), origin, normal), origin, normal)
    }

    /// [`read_against_oracle`] against the crossings `want`.
    fn read_against(
        want: &[f64],
        origin: Point3<f64>,
        normal: Vec3<f64>,
    ) -> Result<Option<usize>, String> {
        read_on(
            (&oval(), |v| oval_at((R, MINOR, OFFSET), v)),
            SPAN,
            want,
            origin,
            normal,
        )
    }

    /// [`read_against`] on `curve` over `span`, the oracle's crossings
    /// placed on the oval written out (`at`).
    fn read_on(
        (curve, at): (&Curve3<f64>, impl Fn(f64) -> Point3<f64>),
        span: (f64, f64),
        want: &[f64],
        origin: Point3<f64>,
        normal: Vec3<f64>,
    ) -> Result<Option<usize>, String> {
        let Ok(got) = cross(&Span::new(curve, span), &plane(origin, normal), band()) else {
            return Ok(None);
        };
        if got.meetings.len() != want.len() {
            return Err(format!(
                "{} meetings, the oracle {want:?}",
                got.meetings.len()
            ));
        }
        for (m, w) in got.meetings.iter().zip(want) {
            let height = (m.place.point() - origin).dot(normal.normalize());
            if height.abs() > band().zero() {
                return Err(format!("a meeting {height} off the plane"));
            }
            let off = (m.place.point() - at(*w)).norm();
            if off > 100.0 * band().escalate() {
                return Err(format!(
                    "a meeting {off} along the oval from the oracle's at {w}"
                ));
            }
        }
        Ok(Some(want.len()))
    }

    /// Which reading `cross` refuses `curve` over `span` against the plane
    /// on, where it refuses on an end that stands in the band's gap off
    /// it, escalated (C5: an end the band reads in its gap owns no
    /// meeting, and a root whose run to it the band does not read
    /// escalates over that run): the run's question whether its end is
    /// off, or the end pass's own reading of the end.
    fn refused_on_a_gap_end(
        curve: &Curve3<f64>,
        span: (f64, f64),
        origin: Point3<f64>,
        normal: Vec3<f64>,
    ) -> Option<geom_core::Predicate> {
        use super::super::carrier_distance::EndRunRead;
        let Err(refusal) = cross(&Span::new(curve, span), &plane(origin, normal), band()) else {
            return None;
        };
        [span.0, span.1].into_iter().find_map(|t| {
            let off = (curve.eval(t) - origin).dot(normal.normalize()).abs();
            let in_gap = off > band().zero() && off <= band().escalate();
            [EndRunRead::Off.erased(), EndRunRead::At.erased()]
                .into_iter()
                .find(|&p| in_gap && refusal.escalated_over(t, p))
        })
    }

    /// **A plane all but parallel to the spiric's** (`[simple.conditioned]`):
    /// tilted by θ from 1e-2 down to 3e-8 about two axes of the oval's
    /// plane, each through a line that crosses the oval twice. The line
    /// where the planes meet is read in the oval's own plane, so a meeting
    /// stands off the exact one by the planes' own conditioning, `1/θ`, and
    /// no worse: every tilt answers both meetings, each on the plane to
    /// within the band's zero and at the oracle's crossing along the oval,
    /// but where an end of the arc stands in the band's gap off the plane
    /// (two poses about `m`, at θ 1e-7 and 3e-8): there it refuses on that
    /// end.
    #[test]
    fn a_plane_near_the_spirics_own_answers_to_its_digits() {
        let tilts = [
            1e-2, 3e-3, 1e-3, 3e-4, 1e-4, 3e-5, 1e-5, 3e-6, 1e-6, 3e-7, 1e-7, 3e-8,
        ];
        let (mut wrong, mut at_a_gap_end) = (Vec::new(), Vec::new());
        for theta in tilts {
            let (sin, cos) = f64::sin_cos(theta);
            for (label, origin, normal) in [
                (
                    "about the axis",
                    Point3::new(OFFSET, 5.0, 0.0),
                    Vec3::new(cos, sin, 0.0),
                ),
                (
                    "about m",
                    Point3::new(OFFSET, 0.0, 0.3),
                    Vec3::new(cos, 0.0, sin),
                ),
            ] {
                match read_against_oracle(origin, normal) {
                    Ok(Some(2)) => {}
                    Ok(None) => match refused_on_a_gap_end(&oval(), SPAN, origin, normal) {
                        Some(reading) => at_a_gap_end.push(reading),
                        None => wrong.push(format!("θ {theta}, {label}: Ok(None)")),
                    },
                    other => wrong.push(format!("θ {theta}, {label}: {other:?}")),
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        assert_eq!(
            at_a_gap_end,
            [super::super::carrier_distance::EndRunRead::Off.erased(); 2],
            "refused on an end in the gap, on its root's run"
        );
    }

    /// **A near miss in the band is no miss** (`[simple.conditioned]`):
    /// the plane square to the oval's own through its tangent line at a
    /// point of the oval (its top, its outermost and innermost points, two
    /// points between), shifted by δ along the oval's normal there, either
    /// way. Within the band's escalation, a miss or a pair of crossings the
    /// band cannot hold, the reading refuses; well clear of the top, it
    /// answers no meeting.
    #[test]
    fn a_plane_missing_the_oval_by_less_than_the_band_refuses() {
        let curve = oval();
        let mut wrong = Vec::new();
        for v in [FRAC_PI_2, 0.0, PI, 0.7, 2.3] {
            let tangent = curve.deriv(v).normalize();
            let normal = Vec3::unit_x().cross(tangent);
            for side in [1.0, -1.0] {
                for delta in [1e-11, 1e-10, 1e-9, 5e-9] {
                    let origin = curve.eval(v) + normal * (side * delta);
                    let got = cross(&Span::new(&curve, SPAN), &plane(origin, normal), band());
                    if got.is_ok() {
                        wrong.push(format!("v {v}, δ {}: {got:?}", side * delta));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        let got = cross(
            &Span::new(&curve, SPAN),
            &plane(Point3::new(0.0, 0.0, MINOR + 0.05), Vec3::unit_z()),
            band(),
        );
        assert!(
            matches!(got, Ok(ref c) if c.meetings.is_empty()),
            "clear of the oval: {got:?}"
        );
    }

    /// The oval of the torus `(R, r)` about `z` cut by `x = offset`, on
    /// the `+y` side, at its minor angle `v`, written out: the oracles'
    /// reading of the oval, apart from `Curve3::eval`.
    fn oval_at((major, minor, offset): (f64, f64, f64), v: f64) -> Point3<f64> {
        let rho = major + minor * v.cos();
        Point3::new(
            offset,
            (rho * rho - offset * offset).sqrt(),
            minor * v.sin(),
        )
    }

    /// The local extremes of `f` over a whole turn: each sample no
    /// greater or no less than its neighbours, narrowed by ternary search.
    fn turn_extremes(f: impl Fn(f64) -> f64) -> Vec<f64> {
        let n = 2_000_i32;
        let at = |i: i32| -PI + 2.0 * PI * f64::from(i) / f64::from(n);
        let mut out = Vec::new();
        for i in 0..n {
            let (below, here, above) = (f(at(i - 1)), f(at(i)), f(at(i + 1)));
            let sense = if here <= below && here <= above {
                1.0
            } else if here >= below && here >= above {
                -1.0
            } else {
                continue;
            };
            let (mut a, mut b) = (at(i - 1), at(i + 1));
            for _ in 0..120 {
                let (p, q) = (a + (b - a) / 3.0, b - (b - a) / 3.0);
                if sense * f(p) < sense * f(q) {
                    b = q;
                } else {
                    a = p;
                }
            }
            out.push(0.5 * (a + b));
        }
        out
    }

    /// The oracle on a leaned plane, from the oval written out (`at`): the
    /// least and the greatest `|height|` off the plane among the local
    /// extremes of the oval's height over its whole turn, and the height's
    /// sign changes over the span, between its ends and the extremes
    /// inside it.
    fn extremes_oracle(
        at: impl Fn(f64) -> Point3<f64>,
        span: (f64, f64),
        origin: Point3<f64>,
        normal: Vec3<f64>,
    ) -> (f64, f64, Vec<f64>) {
        let normal = normal.normalize();
        let f = |v: f64| (at(v) - origin).dot(normal);
        let extremes = turn_extremes(f);
        let heights = extremes.iter().map(|&v| f(v).abs());
        let gap = heights.clone().fold(f64::INFINITY, f64::min);
        let reach = heights.fold(0.0, f64::max);
        let mut breaks = vec![span.0];
        breaks.extend(extremes.into_iter().filter(|&v| span.0 < v && v < span.1));
        breaks.push(span.1);
        breaks.sort_by(f64::total_cmp);
        let roots = breaks
            .windows(2)
            .filter_map(|w| sign_change(&f, w[0], w[1]))
            .collect();
        (gap, reach, roots)
    }

    /// **A near miss is a height off the cutting plane, at any lean**
    /// (`[simple.conditioned]`): the plane through the oval's tangent line
    /// at a point of it (the inner-equator point past the span's end
    /// among them), leaned so the planes' tilt sine is `s`, from square
    /// down to just past the parallel rung, then moved by δ along its own
    /// normal either way. The oracle reads the oval's gap off the plane
    /// from the oval's own evaluation. A gap inside the band's escalation
    /// refuses on this door at every lean, as a tangency or on the ladder's
    /// own rung where the line itself reads in its band; a gap of twice the
    /// escalation or more answers the oracle's crossings, each on the
    /// plane.
    #[test]
    fn a_leaned_plane_missing_the_oval_by_less_than_the_band_refuses() {
        let curve = oval();
        let escalate = band().escalate();
        let least = 1.05 * escalate / lever();
        let mut wrong = Vec::new();
        for s in [1.0_f64, 0.2, 0.05, 0.01, 1e-5, least] {
            let mut in_band = 0;
            for v in [0.0, 0.7, 2.3, -1.1, PI] {
                let across = Vec3::unit_x().cross(curve.deriv(v).normalize());
                let normal = Vec3::unit_x() * (1.0 - s * s).sqrt() + across * s;
                for side in [1.0, -1.0] {
                    for k in [1e-3, 0.1, 0.3, 0.9, 2.5, 10.0] {
                        let origin = curve.eval(v) + normal * (side * k * escalate);
                        let (gap, _, want) = extremes_oracle(
                            |v| oval_at((R, MINOR, OFFSET), v),
                            SPAN,
                            origin,
                            normal,
                        );
                        let label = format!("s {s}, v {v}, δ {}·escalate", side * k);
                        let got = cross(&Span::new(&curve, SPAN), &plane(origin, normal), band());
                        if gap < escalate {
                            in_band += 1;
                            let tangency = matches!(
                                got,
                                Err(ref refusal) if !refusal.windows.is_empty()
                                    && refusal.windows.iter().all(|w| matches!(
                                        w.why,
                                        CrossWhy::Method {
                                            door: crate::curve_face::Door::SpiricPlane,
                                            fault: MeetFault::Unsettled(Unsettled::Tangency)
                                                | MeetFault::Escalated(_),
                                        }
                                    ))
                            );
                            if !tangency {
                                wrong.push(format!("{label}: a gap {gap} in band read {got:?}"));
                            }
                        } else if gap >= 2.0 * escalate {
                            match read_against(&want, origin, normal) {
                                Ok(Some(_)) => {}
                                got => {
                                    wrong.push(format!("{label}: a gap {gap} past it read {got:?}"))
                                }
                            }
                        }
                    }
                }
            }
            if in_band < 40 {
                wrong.push(format!("s {s}: the oracle read {in_band} gaps in band"));
            }
        }
        assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
    }

    /// The oval's point farthest along `-a` over its whole turn, from the
    /// oval written out (`at`).
    fn least_along(at: impl Fn(f64) -> Point3<f64>, a: Vec3<f64>) -> Point3<f64> {
        let f = |v: f64| (at(v) - Point3::origin()).dot(a);
        let v = turn_extremes(f)
            .into_iter()
            .min_by(|&p, &q| f(p).total_cmp(&f(q)))
            .unwrap();
        at(v)
    }

    /// Whether the line × torus ladder itself refuses on a line of the
    /// spiric's plane `x = offset` (the frame every sweep row builds) that
    /// stands `h` off the plane `(origin, normal)`: the lines the door
    /// reads its count on, built here as the two planes' meet.
    fn ladder_refuses(
        (major, minor, offset): (f64, f64, f64),
        (origin, normal): (Point3<f64>, Vec3<f64>),
        h: f64,
    ) -> bool {
        let normal = normal.normalize();
        let dir = geom_core::UnitVec3::along(Vec3::unit_x().cross(normal));
        let a = normal - Vec3::unit_x() * normal.x;
        let foot = Point3::new(offset, 0.0, 0.0);
        let to = (h - (foot - origin).dot(normal)) / a.norm_squared();
        let line = geom::Line {
            origin: foot + a * to,
            dir,
        };
        let axis = geom::Line {
            origin: Point3::origin(),
            dir: geom_core::UnitVec3::exact_z(),
        };
        super::line_torus_roots(line, axis, major, minor, band()).is_err()
    }

    /// **A meeting is on the plane, or it is not answered** (`[bands]`): thin
    /// tubes cut nearly square to the torus's axis, from the oval's top down,
    /// where the ladder's roots stand off the plane by up to ten times the band's
    /// zero. The height of each answered meeting is read on the oval written out,
    /// the two meetings of a plane are one on either side of its top, and the plane
    /// held at another point and facing the other way gives the same two. Red
    /// where a root is answered as the ladder leaves it.
    #[test]
    fn a_meeting_on_a_thin_tube_is_on_the_plane_or_refuses() {
        let normal = Vec3::new(3e-5, 1e-4, 1.0).normalize();
        let (mut wrong, mut answered) = (Vec::new(), [0, 0]);
        for (tally, zero) in answered.iter_mut().zip([1e-6, 1.37e-12]) {
            let band = Band::new(zero, 10.0 * zero).unwrap();
            for i in 0..50 {
                let f = |k: f64| (f64::from(i) * k).fract();
                let major = 1.0 + 9.0 * f(0.618_034);
                let minor = 1e-3 * 100.0_f64.powf(f(0.754_878));
                let torus = (major, minor, (0.05 + 0.9 * f(0.569_840)) * (major - minor));
                let ring = geom::RingTorus::fixture(major, minor, geom_core::Tol::witness());
                let (axis, x) = (Vec3::unit_z(), Vec3::unit_x());
                let curve = Curve3::spiric(Point3::origin(), axis, x, ring, torus.2, band).unwrap();
                let top = least_along(|v| oval_at(torus, v), -normal);
                for step in 1..24 {
                    let span = band.escalate();
                    let deep = span * (1.5 * minor / span).powf(f64::from(step) / 24.0);
                    let origin = top - normal * deep;
                    let read = cross(&Span::new(&curve, SPAN), &plane(origin, normal), band);
                    let Ok(got) = read else { continue };
                    let at: Vec<_> = (got.meetings.iter())
                        .map(|m| oval_at(torus, m.place.value()))
                        .collect();
                    *tally += at.len();
                    // The same plane, held elsewhere on it and facing the other way.
                    let held = origin + Vec3::new(1.0, 0.0, -normal.x / normal.z) * 0.7;
                    let again = cross(&Span::new(&curve, SPAN), &plane(held, -normal), band);
                    let apart = again.map_or(0.0, |again| {
                        (got.meetings.iter().zip(&again.meetings))
                            .map(|(m, n)| (m.place.point() - n.place.point()).norm())
                            .fold(0.0, f64::max)
                    });
                    let off = |p: &Point3<f64>| (*p - origin).dot(normal).abs() > 1.001 * zero;
                    let sides = at.len() == 2 && (at[0].y - top.y) * (at[1].y - top.y) >= 0.0;
                    if at.iter().any(off) || sides || apart > 1e-3 * zero {
                        wrong.push((torus, zero, deep, at));
                    }
                }
            }
        }
        assert!(
            wrong.is_empty(),
            "{} of {answered:?}: {wrong:?}",
            wrong.len()
        );
        assert!(answered[0] > 75 && answered[1] > 400, "{answered:?}");
    }

    /// **Over a box of poses, a meeting is answered only where all of its height
    /// is in the band's zero**: the plane `y = 5`, stood off by a box `wide` zeros
    /// across. The meeting's parameter is then a box too, and the height of the
    /// oval over all of it is what is read.
    #[test]
    fn a_meetings_height_is_read_over_the_whole_box() {
        use geom_core::test_support::RawEnds;
        use geom_core::{Interval, Real};
        let k = Interval::from_f64;
        let along = |v: Vec3<f64>| Vec3::new(k(v.x), k(v.y), k(v.z));
        let origin = Point3::new(k(0.0), k(0.0), k(0.0));
        let curve = Curve3::Spiric {
            frame: Frame::new(origin, along(Vec3::unit_z()), along(Vec3::unit_x())),
            ring: geom::RingTorus::fixture(k(R), k(MINOR), geom_core::Tol::witness()),
            offset: k(OFFSET),
        };
        let zero = band().zero();
        // Each answered meeting's height off the plane, at its farthest member.
        let read = |wide: f64| {
            let off = 0.5 * wide * zero;
            let y = Interval::from_bounds(5.0 - off, 5.0 + off);
            let at = Point3::new(k(0.0), y, k(0.0));
            let frame = Frame::new(at, along(Vec3::unit_y()), along(Vec3::unit_x()));
            let span = Span::new(&curve, (k(SPAN.0), k(SPAN.1)));
            let found = cross(&span, &Surface::Plane { frame }, band()).ok()?;
            let heights = found.meetings.iter().map(|m| {
                let height = m.place.point().y - y;
                height.lo().abs().max(height.hi().abs())
            });
            Some(heights.collect::<Vec<f64>>())
        };
        for wide in [0.0, 1e-3] {
            let heights = read(wide);
            assert_eq!(heights.map(|h| h.len()), Some(2), "{wide} zeros across");
        }
        for wide in [0.0, 1e-3, 0.1, 0.3, 1.0, 3.0] {
            let heights = read(wide).unwrap_or_default();
            assert!(
                heights.iter().all(|h| *h <= zero),
                "{wide} zeros across: {heights:?}"
            );
        }
        assert!(read(3.0).is_none(), "past the zero");
    }

    /// **An oval wholly inside the band off the cutting plane refuses**
    /// (`[simple.conditioned]`): over tori from thin tubes near the inner
    /// equator to fat ones near `offset → R − r`, the plane leaned off the
    /// oval's by a tilt sine `s` about three directions of the oval's
    /// plane, from just past the parallel rung up, and stood `g` off the
    /// oval's extreme across its line, either way. Where the oval's width
    /// across the line is under its cover ball's radius, a small `s`
    /// leaves the whole oval at heights between `g` and `g + s·width`,
    /// inside the escalation, where no line the band reads meets it. That
    /// is the oval's aspect, about `√(R/r)` as `offset → R − r`, not its
    /// tube's thickness: the long ovals hold the pose, and the round ones
    /// (the two fattest tubes and the module's own) do not. The oracle
    /// reads the oval written out over its whole turn (and checks
    /// `Curve3::eval` against it): every gap inside the escalation
    /// refuses, and every gap of twice it or more answers the oracle's
    /// crossings, except where the line × torus ladder itself refuses on
    /// one of the door's lines (its band about the tube's top and bottom
    /// circles is wide, `line_torus_roots`), and where an end of the arc
    /// stands in the band's gap off the plane, which refuses on that end
    /// (C5): on the root's run to it, or, where a point of that run is
    /// decided off, on the end's own reading. The review's poses are pinned
    /// beside the sweep.
    #[test]
    fn an_oval_wholly_inside_the_band_off_the_plane_refuses() {
        let escalate = band().escalate();
        let span = (-3.1, 3.1);
        let mut wrong = Vec::new();
        let (mut excused, mut at_a_gap_end) = (0, Vec::new());
        for (torus, long) in [
            ((5.0, 0.1, 4.85), true),
            ((5.0, 0.05, 4.94), true),
            ((5.0, 0.01, 4.985), true),
            ((5.0, 0.5, 4.45), true),
            ((5.0, 1.0, 3.99), true),
            ((5.0, 4.0, 0.95), false),
            ((5.0, 4.5, 0.49), false),
            ((R, MINOR, OFFSET), false),
        ] {
            let (major, minor, offset) = torus;
            let curve = Curve3::spiric(
                Point3::origin(),
                Vec3::unit_z(),
                Vec3::unit_x(),
                geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
                offset,
                band(),
            )
            .unwrap();
            let at = |v: f64| oval_at(torus, v);
            let drift = (0..64)
                .map(|i| {
                    let v = -PI + 2.0 * PI * f64::from(i) / 64.0;
                    (curve.eval(v) - at(v)).norm()
                })
                .fold(0.0, f64::max);
            if drift > 1e-12 {
                wrong.push(format!("torus {torus:?}: eval stands {drift} off the oval"));
            }
            let arm = curve
                .cover_over(geom::cover::ParamWindow::new(span.0, span.1))
                .unwrap()
                .ball()
                .1;
            let least = 1.05 * escalate / arm;
            let mut wholly = 0;
            for a in [Vec3::unit_z(), Vec3::unit_y(), Vec3::new(0.0, 0.6, 0.8)] {
                for side in [1.0, -1.0] {
                    let low = least_along(at, a * side);
                    for s in [1.0, 1.4, 2.0, 3.0, 10.0, 100.0, 1e4].map(|k| k * least) {
                        let normal = Vec3::unit_x() * (1.0 - s * s).sqrt() + a * s;
                        for g in [0.02, 0.3, 0.7, 2.5, 10.0, -2.5, -10.0] {
                            let origin = low - normal * (side * g * escalate);
                            let (gap, reach, want) = extremes_oracle(at, span, origin, normal);
                            let label = format!(
                                "torus {torus:?}, across {a:?}, s {s:e}, side {side}, \
                                 g {g}·escalate"
                            );
                            if gap < escalate {
                                wholly += usize::from(reach < escalate);
                                let got =
                                    cross(&Span::new(&curve, span), &plane(origin, normal), band());
                                if got.is_ok() {
                                    wrong
                                        .push(format!("{label}: a gap {gap} in band read {got:?}"));
                                }
                            } else if gap >= 2.0 * escalate {
                                match read_on((&curve, at), span, &want, origin, normal) {
                                    Ok(Some(_)) => {}
                                    Ok(None)
                                        if [0.0, escalate, -escalate].into_iter().any(|h| {
                                            ladder_refuses(torus, (origin, normal), h)
                                        }) =>
                                    {
                                        excused += 1;
                                    }
                                    Ok(None) => {
                                        match refused_on_a_gap_end(&curve, span, origin, normal) {
                                            Some(reading) => at_a_gap_end.push(reading),
                                            None => wrong.push(format!(
                                                "{label}: a gap {gap} past it read Ok(None)"
                                            )),
                                        }
                                    }
                                    got => wrong
                                        .push(format!("{label}: a gap {gap} past it read {got:?}")),
                                }
                            }
                        }
                    }
                }
            }
            if long && wholly == 0 {
                wrong.push(format!("torus {torus:?}: no oval wholly in band"));
            }
            eprintln!("torus {torus:?}: arm {arm}, {wholly} ovals wholly in band");
        }
        eprintln!("{excused} past the band refused on the ladder's own band");
        // Refused on the root's run to the end, or, where a point of that
        // run is decided off, on the end's own reading (`cross`'s end pass).
        let on = |p: geom_core::Predicate| at_a_gap_end.iter().filter(|&&r| r == p).count();
        let (off, at) = (
            super::super::carrier_distance::EndRunRead::Off,
            super::super::carrier_distance::EndRunRead::At,
        );
        assert_eq!(
            (on(off.erased()), on(at.erased()), at_a_gap_end.len()),
            (6, 2, 8),
            "past the band, refused on an end in the gap: {at_a_gap_end:?}"
        );
        // The review's poses: torus (5, 0.1) at 4.85, the plane through
        // the oval's lowest point 0.02 of the escalation under it.
        let torus = (5.0, 0.1, 4.85);
        let curve = Curve3::spiric(
            Point3::origin(),
            Vec3::unit_z(),
            Vec3::unit_x(),
            geom::RingTorus::fixture(torus.0, torus.1, geom_core::Tol::witness()),
            torus.2,
            band(),
        )
        .unwrap();
        for s in [2.2e-8, 2.3e-8, 3e-8, 4e-8] {
            let normal = Vec3::new(1.0, 0.0, s).normalize();
            let origin = Point3::new(4.85, 1.0, -0.1) - normal * (0.02 * escalate);
            let (_, reach, _) = extremes_oracle(|v| oval_at(torus, v), span, origin, normal);
            let got = cross(&Span::new(&curve, span), &plane(origin, normal), band());
            if reach >= escalate || got.is_ok() {
                wrong.push(format!(
                    "the review's pose at s {s}: the oval reaches {reach} off, read {got:?}"
                ));
            }
        }
        assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
    }

    /// **A graze of the other oval refuses**: a plane that touches the
    /// mirror oval from above and climbs past this one, through its cover
    /// ball. It misses this oval, but the line × torus ladder reads the whole
    /// line, which grazes the torus there, so the reading refuses rather than
    /// answer a count it cannot certify.
    #[test]
    fn a_line_grazing_the_mirror_oval_refuses() {
        let curve = oval();
        let (centre, radius) = ball();
        let normal = leaning(0.25 * (radius - MINOR) / centre.y);
        let mirror = |v: f64| {
            let p = oval_at((R, MINOR, OFFSET), v);
            Point3::new(p.x, -p.y, p.z)
        };
        let height = |v: f64| (mirror(v) - Point3::origin()).dot(normal);
        let top = turn_extremes(height)
            .into_iter()
            .max_by(|&a, &b| height(a).total_cmp(&height(b)))
            .unwrap();
        let got = cross(
            &Span::new(&curve, SPAN),
            &plane(mirror(top), normal),
            band(),
        );
        assert!(got.is_err(), "{got:?}");
    }

    /// **Tangent**: a plane touching the oval at its top, where the line
    /// `P ∩ Q` grazes the torus's top circle: the ladder's count is
    /// uncertain there, so the reading refuses typed over the span and
    /// claims no crossing.
    #[test]
    fn a_plane_touching_the_oval_refuses_its_graze() {
        let curve = oval();
        let got = cross(
            &Span::new(&curve, SPAN),
            &plane(Point3::new(0.0, 0.0, MINOR), Vec3::unit_z()),
            band(),
        );
        let Err(refusal) = got else {
            panic!("a graze reads as a crossing: {got:?}");
        };
        assert!(refusal.found.is_empty(), "{refusal:?}");
        assert!(
            refusal.windows.iter().all(|w| matches!(
                w.why,
                CrossWhy::Method {
                    fault: MeetFault::Unsettled(_) | MeetFault::Escalated(_),
                    ..
                }
            )),
            "{refusal:?}"
        );
    }

    /// **A graze window across the oval's seam is held at both ends of a
    /// span a period long** (`on_span` reads the carrier's own period, a
    /// spiric's as a conic's): the plane touching the oval's top, read on
    /// the period that starts at the touch, refuses with a window at its
    /// start and one at its end. Red where only a conic's windows are
    /// copied a period on: the end's piece is lost.
    #[test]
    fn a_graze_across_the_ovals_seam_is_held_at_both_ends() {
        let curve = oval();
        let top = plane(Point3::new(0.0, 0.0, MINOR), Vec3::unit_z());
        let Err(on_span) = cross(&Span::new(&curve, SPAN), &top, band()) else {
            panic!("the graze refuses")
        };
        let w = on_span.windows[0].window;
        let at = geom::mid_param(w.0, w.1);
        let Some(period) = curve.period() else {
            panic!("a spiric oval repeats")
        };
        let period = period.length();
        let span = (at, at + period);
        let Err(seam) = cross(&Span::new(&curve, span), &top, band()) else {
            panic!("the graze at the seam refuses")
        };
        let starts = seam.windows.iter().any(|x| x.window.0 == span.0);
        let ends = seam.windows.iter().any(|x| x.window.1 == span.1);
        assert!(starts && ends, "a window at each end: {seam:?}");
    }

    /// **The convention**: a spiric spelled past its mint outside the
    /// two-oval regime, or within the band of its edge, refuses typed on
    /// the regime's rung with the regime's margin, never a fault.
    #[test]
    fn a_spiric_outside_its_two_oval_convention_refuses_typed() {
        let gap = R - MINOR;
        for offset in [gap + 0.5, 0.0, gap - 5e-9, gap - 5e-10, gap - 1e-13] {
            let curve = Curve3::Spiric {
                frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                ring: geom::RingTorus::fixture(R, MINOR, geom_core::Tol::witness()),
                offset,
            };
            let got = cross(
                &Span::new(&curve, SPAN),
                &plane(Point3::new(0.0, 5.0, 0.0), Vec3::unit_y()),
                band(),
            );
            let Err(refusal) = got else {
                panic!("offset {offset}: read {got:?}");
            };
            assert!(
                matches!(
                    refusal.windows[..],
                    [crate::curve_face::Undecided {
                        why: CrossWhy::Pose(PoseRefusal::InBand {
                            rung: crate::curve_face::PoseRung::SpiricRegime,
                            ..
                        }),
                        ..
                    }]
                ),
                "offset {offset}: {refusal:?}"
            );
        }
    }
}
