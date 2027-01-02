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
        let angle = f64::atan2(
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
