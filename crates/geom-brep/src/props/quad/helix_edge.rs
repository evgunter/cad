//! **A screw's wall's column on a cylinder about its axis, as the rotational
//! lane reads it** ([`TrimEdgeQ::of_helix`]): a helix is a straight line of
//! the cylinder's chart, both coordinates in proportion to the wall's own, so
//! its Green terms are closed forms and no turn of it is walked.

use geom::Frame;
use geom::surfaces::screw_fit::WallHelix;
use geom_core::interval::{Interval, certified_hi, max_bound};
use geom_core::{Bounds, Real, Vec3};

use super::rotational::{HarmChan, TrimEdgeQ};
use super::trig_at_limit;
use crate::props::bracket::{mid, pt, tau_bracket};

impl TrimEdgeQ {
    /// **`helix`, a column of a screw's wall, on the chart of the cylinder
    /// about `cylinder` of `radius`**, over `(t0, t1)`
    /// of a carrier on which the wall's `v` is `at0 + rate·t`. The carrier is
    /// within `env` of the wall's column, and `ends`, the image's chart points
    /// at `t0` and `t1` as the loop reads it, say which turn it starts on.
    ///
    /// The image is the straight line through the helix's angle at `t = 0`,
    /// and its envelope is the most that the carrier is off that line's points
    /// in space: `env`, what the column is off its helix, and the two helices'
    /// own difference, a line in `t` and a turning vector. So the two axes
    /// need not be one, nor the helix's radius the cylinder's.
    ///
    /// `None` where a number that it needs is not finite, or the cylinder's
    /// axis is not shown to run one way along the screw's.
    #[must_use]
    pub fn of_helix(
        helix: &WallHelix,
        (cylinder, radius): (&Frame<Interval>, Interval),
        (at0, rate): (Interval, Interval),
        (t0, t1): (Interval, Interval),
        forward: bool,
        ends: [(Interval, Interval); 2],
        env: Interval,
    ) -> Option<Self> {
        let screw = &helix.frame;
        let along = screw.axis().dot(cylinder.axis()).ends()?;
        let one_way = if along.lo() > 0.0 {
            1.0
        } else if along.hi() < 0.0 {
            -1.0
        } else {
            return None;
        };
        // The helix at `t`: `start + climb·t + cos(turn·t)·from +
        // sin(turn·t)·aside`.
        let (s, c) = (helix.turn * at0).sin_cos();
        let (x, y) = helix.at;
        let (x, y) = (x * c - y * s, x * s + y * c);
        let from = screw.u_ref() * x + screw.v_ref() * y;
        let aside = screw.v_ref() * x - screw.u_ref() * y;
        let start = screw.origin() + screw.axis() * (helix.rise * at0);
        let climb = screw.axis() * (helix.rise * rate);
        let turn = helix.turn * rate;

        // The line on the chart, at numbers of its own.
        let off = start + from - cylinder.origin();
        // atan2: chart — the line's own angle, a number that the padding is measured from
        let angle = Real::atan2(
            mid(off.dot(cylinder.v_ref())),
            mid(off.dot(cylinder.u_ref())),
        );
        let height = pt(mid((start - cylinder.origin()).dot(cylinder.axis())));
        let steep = pt(mid(climb.dot(cylinder.axis())));
        let (s, c) = pt(angle).sin_cos();
        let out = (cylinder.u_ref() * c + cylinder.v_ref() * s) * radius;
        let round = (cylinder.v_ref() * c - cylinder.u_ref() * s) * (radius * pt(one_way));

        let apart = |t: Interval| {
            (start - (cylinder.origin() + cylinder.axis() * height))
                + (climb - cylinder.axis() * steep) * t
        };
        let length = |v: Vec3<Interval>| certified_hi(v.norm());
        let level = max_bound(length(apart(t0)), length(apart(t1)));
        let strays = pt(level) + pt(length(from - out)) + pt(length(aside - round)) + pt(helix.off);
        let env = env + strays;

        // Which turn: the image's own name for the start, less the line's.
        let turn = turn * pt(one_way);
        // period: angle — whole turns of an angle about the axis, counted at f64
        let whole = ((mid(ends[0].0) - angle - mid(turn * t0)) / core::f64::consts::TAU).round();
        if !(certified_hi(env) + whole).is_finite() {
            return None;
        }
        let channel = |c0: Interval, cl: Interval| HarmChan {
            c0,
            ca: Interval::zero(),
            cb: Interval::zero(),
            cl,
        };
        Some(Self {
            u: channel(pt(angle) + pt(whole) * tau_bracket(), turn),
            v: channel(height, steep),
            t0,
            t1,
            forward,
            trig0: trig_at_limit(t0),
            trig1: Some(trig_at_limit(t1)),
            env,
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use geom::surfaces::screw_fit::{ScrewNet, fit_section, turn_spans, wall};
    use geom::{Curve3, Screw, SweptByScrew};
    use geom_core::{Point3, Tol, UnitVec3, Vec3};

    /// **The edge's envelope holds the stored column**, from the chart's line
    /// that stands for it, at every point of it: on the cylinder that the
    /// column is on, on one of another radius, and on one whose axis stands
    /// beside the screw's and leans. On its own cylinder the envelope is what
    /// the wall's fit is off, and no number of times more than what the column
    /// is measured to be.
    ///
    /// *Red where* any part of the pad is left out: the wall's stray, which is
    /// all of it on the column's own cylinder, or the two helices' difference.
    #[test]
    fn the_envelope_holds_the_stored_column() {
        let tol = Tol::witness();
        let axis = Vec3::new(1.0, 2.0, 2.0) / 3.0;
        let out = Vec3::new(2.0, 1.0, -2.0) / 3.0;
        let frame = Frame::new(Point3::new(0.3, -0.2, 0.1), axis, out);
        let (radius, low) = (3.0e-3, 2.5e-3);
        for (climb, turns) in [(1.0e-3, 0.7), (-1.0e-3, 3.0), (1.0e-3, 11.0)] {
            let at = |r: f64, z: f64| frame.at_local((r, 0.0, z));
            let (a, b) = (at(radius, 0.1e-3), at(low, 0.4e-3));
            let flank = b - a;
            let s = SweptByScrew {
                screw: Screw { frame, climb },
                curve: Curve3::line(a, UnitVec3::along(flank)),
                span: (0.0, flank.norm()),
                rise: turns * 1.0e-3,
            };
            let section = fit_section(&s, tol).unwrap();
            let spans = turn_spans(&s.screw, s.rise, section.reach(), tol).unwrap();
            let fit = wall(&s, &section, spans).unwrap().fit;
            let net = ScrewNet::read(&s, &fit).unwrap();
            let helix = net.helix(0.0).unwrap();
            let end = net.chart_end();

            let lifted = |f: &Frame<f64>| {
                let v = |v: Vec3<f64>| Vec3::new(pt(v.x), pt(v.y), pt(v.z));
                let o = f.origin();
                Frame::new(
                    Point3::new(pt(o.x), pt(o.y), pt(o.z)),
                    v(f.axis()),
                    v(f.u_ref()),
                )
            };
            let beside = Frame::new(
                frame.origin() + frame.u_ref() * 3.0e-10,
                (frame.axis() + frame.v_ref() * 2.0e-8).normalize(),
                frame.u_ref(),
            );
            for (what, cylinder, radius) in [
                ("its own", frame, radius),
                ("another radius", frame, radius + 5.0e-10),
                ("beside it", beside, radius),
            ] {
                let image = |v: f64| {
                    let p = fit.eval(0.0, v) - cylinder.origin();
                    let (x, y) = (p.dot(cylinder.u_ref()), p.dot(cylinder.v_ref()));
                    (pt(y.atan2(x)), pt(p.dot(cylinder.axis())))
                };
                let edge = TrimEdgeQ::of_helix(
                    &helix,
                    (&lifted(&cylinder), pt(radius)),
                    (Interval::zero(), Interval::one()),
                    (Interval::zero(), pt(end)),
                    true,
                    [image(0.0), image(end)],
                    Interval::zero(),
                )
                .unwrap();
                let env = certified_hi(edge.env);
                let most = (0..=400_u32)
                    .map(|k| {
                        let t = end * f64::from(k) / 400.0;
                        let (u, v) = (
                            mid(edge.u.c0) + mid(edge.u.cl) * t,
                            mid(edge.v.c0) + mid(edge.v.cl) * t,
                        );
                        let on = cylinder.origin()
                            + (cylinder.u_ref() * u.cos() + cylinder.v_ref() * u.sin()) * radius
                            + cylinder.axis() * v;
                        on.distance(fit.eval(0.0, t))
                    })
                    .fold(0.0, f64::max);
                // What this row's own arithmetic may add to what it measures.
                assert!(
                    most <= env + 1.0e-15,
                    "{what}, {turns} turns: {most:e} of {env:e}"
                );
                if what == "its own" {
                    assert!(
                        most > 1.0e-14 && env <= 20.0 * most,
                        "{turns} turns: {env:e} for {most:e}"
                    );
                }
            }
        }
    }
}
