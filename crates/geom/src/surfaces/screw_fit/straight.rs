//! **The chart that a straight section's wall is straight along.**
//!
//! A line carried by a screw is straight along itself, wherever the screw
//! has taken it. In the wall's own chart that is no axis: a row at one `v`
//! is a section square to the screw's axis, which a line that leans crosses
//! as it turns. With `h = k·v` the height and `z(u) = z₀ + d·u` the line's,
//! the wall is `S(u, v) = screw(k·v − z(u))·C(u)`, so along
//!
//! ```text
//! w = v − σ·u,      σ = d/k
//! ```
//!
//! held, the screw's motion is held, and the point runs along the line
//! moved. In `(u, w)`, with `θ` the turn, `ω` its rate in `h` and `C⊥` the
//! line square to the axis,
//!
//! ```text
//! S_uu = 0,   |S_uw| = |ω·k|·|C'⊥|,   |S_ww| = (ω·k)²·|C⊥|,
//! ```
//!
//! each the same at every `w`. The `σ` held is a number near `d/k`, and what
//! it is off by turns the line by `ω·(k·σ − d)` along it, which each bound
//! is charged.

use geom_core::interval::certified_hi;
use geom_core::{Interval, Real};

use super::{ScrewNet, point, up};

/// **A screw's wall on the chart that its line runs along** (module docs):
/// `(u, w)`, with `w = v − slope·u`. The bounds are certified and hold at
/// every `w`, of the described wall; the fit is within `stray` of it at the
/// same point of the chart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StraightWall {
    /// How far the line runs along `v` for each unit of `u`.
    pub slope: f64,
    /// The chart's end in `v`, whose start is 0.
    pub end: f64,
    /// Above `|S_u|` and `|S_w|`.
    pub first: (f64, f64),
    /// `S_u·S_w`, which is the same at every point of the wall: the middle of
    /// what encloses it, so a bound on nothing.
    pub across: f64,
    /// Above `|S_uu|`, `|S_uw|` and `|S_ww|`.
    pub second: (f64, f64, f64),
    /// Above how far the fit is from the described wall, in metres.
    pub stray: f64,
}

impl ScrewNet {
    /// The chart that this wall is straight along ([`StraightWall`]), or
    /// `None` where its curve is no line or a number is not finite.
    #[must_use]
    pub fn straight(&self) -> Option<StraightWall> {
        let ((a, b), frame) = (self.of.span, &self.of.screw.frame);
        let axis = crate::Line {
            origin: frame.origin(),
            dir: frame.axis_unit(),
        };
        let region = (self.of.curve).cover_over(crate::cover::ParamWindow { lo: a, hi: b });
        let reach = region.ok()?.farthest_from(&crate::cover::Site::Line(axis));
        let [(ax, ay, az), (bx, by, bz)] = match &self.of.curve {
            crate::Curve3::Line(line) => [a, b].map(|t| frame.local(line.at(t))),
            _ => return None,
        };
        let (across, along) = ((bx - ax, by - ay), bz - az);
        let (spans, width) = self.spans();
        let end = Interval::integer(spans) * point(width);
        let climb = self.of.rise / end;
        let slope = geom_core::interval::middle_of(along / climb);
        let held = climb * point(slope);
        let size = |x: Interval, y: Interval| (x.powi(2) + y.powi(2)).sqrt();
        let turn = (self.of.screw.rate() * climb).abs();
        let left = (self.of.screw.rate() * (held - along)).abs();
        let (step, two) = (size(across.0, across.1), Interval::integer(2));
        let round = step + left * reach;
        // The frame's vectors are unit and square to within the skew.
        let world = point(up(1.0, self.skew));
        let hi = |x: Interval| certified_hi(x * world);
        let wall = StraightWall {
            slope,
            end: certified_hi(end),
            first: (hi(size(round, held)), hi(size(turn * reach, climb))),
            // The turn carries `a + u·(b − a)` square to itself, and
            // `a × (b − a) = a × b` whatever the `u`.
            across: geom_core::interval::middle_of(
                self.of.screw.rate() * climb * (ax * by - ay * bx) + climb * held,
            ),
            second: (
                hi(two * left * step + left.powi(2) * reach),
                hi(turn * round),
                hi(turn.powi(2) * reach),
            ),
            stray: self.strays().ok()?.hull_sup,
        };
        let (p, q) = (wall.first, wall.second);
        let read = [slope, wall.end, p.0, p.1, wall.across];
        (read.iter().chain(&[q.0, q.1, q.2, wall.stray]))
            .all(|x| x.is_finite())
            .then_some(wall)
    }
}
