//! **Lines, circles and conics through a point of an ellipse held on its
//! arc** (`work/oneround/an-arc-held-ellipses-readers-decide-apart-from-its-derived-centre.md`):
//! the ellipse's centre is derived a megametre off and rounded at its
//! semi-axes' scale, and every reading of where it is goes through the
//! conic from its anchor, the seam at the anchor.
//!
//! The sections are the ladder's fat one (`b = 0.3a`) and a thin one
//! (`b = 1.04·√a`, a tip of about a metre's curvature radius), at `a` =
//! 1e6 and 1e9; the poses stand `0.3 m` and `5 m` of arc from the
//! anchor, the witness curves a metre across on the fat sections and a
//! tenth of the tip's radius on the thin ones. Each pose's meeting is
//! placed within the band's escalation of a point computed here: the
//! point it is built through, the vertex, or a Newton solve along the arc
//! of the witness's own equation. Those are independent of the kernel's
//! meeting and clearance readings, not of its evaluator: each is
//! `point_at`, directly or under the Newton iteration, which beside the
//! anchor holds the stored-numbers curve to its coordinates' rounding.
//! Its twin moved `30ε` apart reads no meeting.
//!
//! **Every pose is owed a right answer**, at `f64` and at `Interval`: each
//! stands within metres of its anchor, in the session box, the seam at the
//! anchor. A refusal passes only where [`REFUSING`] lists the pose, lane,
//! band and row, with its reason; a listed pose that answers is red too.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Conic, Curve3, Ellipse};
use geom_core::{Band, Interval, Point3, Real, Tol, Vec3};

use super::{MeetFault, Span, meet};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The row of [`REFUSING`] this run reads: `"1e-6"`, `"1e-9"`, or
/// `"least"` at the least ε the CI runs (`.config/least-eps`).
fn band_row() -> &'static str {
    match test_utils::eps_row(Tol::witness().eps()).as_str() {
        "1e-6" => "1e-6",
        "1e-9" => "1e-9",
        "least" => "least",
        _ => "unlisted",
    }
}

const ANCHOR: (f64, f64, f64) = (1.3, -0.7, 0.4);
const AXIS: (f64, f64, f64) = (0.5522240050794545, 0.3110026418424273, 0.7735153553621528);
const TOWARD: (f64, f64, f64) = (0.6816514125372342, -0.702621773621506, -0.20414209516648582);

fn v((x, y, z): (f64, f64, f64)) -> Vec3<f64> {
    Vec3::new(x, y, z)
}

/// The stored numbers `plane_cone_section` mints on the arc-held ladder,
/// `b` the other semi-axis.
fn section(a: f64, b: f64) -> Ellipse<f64> {
    Ellipse::anchored(
        Point3::new(ANCHOR.0, ANCHOR.1, ANCHOR.2),
        v(AXIS),
        v(TOWARD),
        geom_core::Size::fixture(a),
        geom_core::Size::fixture(b),
    )
}

/// A pose `s` metres of arc from the anchor of the section `(a, b)`.
struct Near {
    a: f64,
    b: f64,
    e: Ellipse<f64>,
    carrier: Curve3<f64>,
    theta: f64,
    p: Point3<f64>,
    tan: Vec3<f64>,
    n: Vec3<f64>,
    d: Vec3<f64>,
    span: (f64, f64),
    /// The metres of arc from the anchor.
    s: f64,
    /// The witness curves' size: a metre on the fat sections, a tenth of
    /// the tip's radius of curvature `b²/a` on the thin ones, so a witness
    /// crosses the arc once and not the tip's far side.
    r: f64,
}

fn near_on(a: f64, b: f64, s: f64) -> Near {
    let e = section(a, b);
    let theta = s / b;
    let (p, tan, n) = (
        e.point_at(theta),
        e.derivative_at(theta).normalize(),
        e.axis(),
    );
    let r = (0.1 * b * b / a).min(1.0);
    let half = (10.0 * r + 2.0 * s.abs()) / b;
    Near {
        a,
        b,
        e,
        carrier: Curve3::Ellipse(e),
        theta,
        p,
        tan,
        n,
        d: tan.cross(n).normalize(),
        span: (theta - half, theta + half),
        s,
        r,
    }
}

/// The fat section at `0.3 m`, the shape the base answered wrongly on.
fn near(a: f64) -> Near {
    near_on(a, 0.3 * a, 0.3)
}

/// Every section and place the meeting rows read.
fn poses() -> Vec<Near> {
    let mut out = Vec::new();
    for a in [1e6, 1e9] {
        for b in [0.3 * a, 1.04 * a.sqrt()] {
            for s in [0.3, 5.0] {
                out.push(near_on(a, b, s));
            }
        }
    }
    out
}

impl Near {
    fn what(&self) -> String {
        format!("a = {:e}, b = {:e}, θ = {:e}", self.a, self.b, self.theta)
    }

    /// The ellipse's point nearest a curve's zero `g` along the arc
    /// from `θ`, by Newton on `g(P(θ))` with a central difference: the
    /// independent truth for a crossing the pose does not pass through.
    fn crossing(&self, g: impl Fn(Point3<f64>) -> f64, from: f64) -> Point3<f64> {
        let mut t = from;
        let h = 1e-4 / self.b;
        for _ in 0..60 {
            let (gm, gp) = (g(self.e.point_at(t - h)), g(self.e.point_at(t + h)));
            let step = g(self.e.point_at(t)) / ((gp - gm) / (2.0 * h));
            t -= step;
            if (step * self.b).abs() < 1e-18 {
                break;
            }
        }
        self.e.point_at(t)
    }
}

/// A reading's meeting points, or its refusal.
type Read = Result<Vec<Point3<f64>>, MeetFault>;

/// `x` over `sx` against `y` over `sy`, at `f64` and at `Interval` (the
/// middles of the meetings' enclosures).
fn read(x: &Curve3<f64>, sx: (f64, f64), y: &Curve3<f64>, sy: (f64, f64)) -> (Read, Read) {
    let band = band();
    let at = meet(&Span::new(x, sx), &Span::new(y, sy), band)
        .map(|m| m.points.iter().map(|p| p.point).collect())
        .map_err(|r| r.fault);
    let i = <Interval as Real>::from_f64;
    let mid = |x: Interval| 0.5 * (geom_core::Bounds::lo(x) + geom_core::Bounds::hi(x));
    let (xi, yi) = (
        x.map_scalar(geom_core::lift::Stated(i)),
        y.map_scalar(geom_core::lift::Stated(i)),
    );
    let at_i = meet(
        &Span::new(&xi, (i(sx.0), i(sx.1))),
        &Span::new(&yi, (i(sy.0), i(sy.1))),
        band,
    )
    .map(|m| {
        m.points
            .iter()
            .map(|p| Point3::new(mid(p.point.x), mid(p.point.y), mid(p.point.z)))
            .collect()
    })
    .map_err(|r| r.fault);
    (at, at_i)
}

/// The row a refusal names: a meter's row, or a gap decision's
/// predicate.
fn named(fault: &MeetFault) -> Option<&'static str> {
    match fault {
        MeetFault::Unsettled(crate::roots::Unsettled::Meter { row }) => Some(row),
        MeetFault::Escalated(i) | MeetFault::Touch(i) => i.predicate,
        _ => None,
    }
}

/// A refusal's kind and row, for a red row's message.
fn brief(fault: &MeetFault) -> String {
    let kind = match fault {
        MeetFault::Escalated(_) => "Escalated",
        MeetFault::Touch(_) => "Touch",
        MeetFault::Unsettled(_) => "Unsettled",
        _ => "other",
    };
    match named(fault) {
        Some(row) => format!("{kind}({row})"),
        None => format!("{fault:?}"),
    }
}

/// One family's pose: a witness curve lifted by `lift` along the
/// direction its twin is moved, over `wspan`, read against the ellipse
/// over `espan`, the ellipse first or second.
struct Case<'a, W> {
    f: &'a Near,
    family: &'static str,
    what: String,
    witness: W,
    wspan: (f64, f64),
    espan: (f64, f64),
    ellipse_first: bool,
    at: Point3<f64>,
}

impl<W: Fn(f64) -> Curve3<f64>> Case<'_, W> {
    fn read(&self, ellipse: &Curve3<f64>, lift: f64) -> (Read, Read) {
        let w = (self.witness)(lift);
        if self.ellipse_first {
            read(ellipse, self.espan, &w, self.wspan)
        } else {
            read(&w, self.wspan, ellipse, self.espan)
        }
    }

    /// The pose meets within the band's escalation of `at`, and its twin
    /// `30ε` apart does not, at `f64` and at `Interval`. **Every pose here
    /// is owed a right answer** (each stands within metres of its anchor,
    /// in the session box, the seam at the anchor), judged against the
    /// truth point the row computes: a refusal passes only where
    /// [`REFUSING`] lists that pose, lane and row, with its reason. Every
    /// failure is returned, and every listed refusal this pose met.
    fn check(&self) -> (Vec<String>, Vec<Listed>) {
        let e = band().escalate();
        let thirty = 30.0 * band().zero();
        let (mut out, mut met) = (Vec::new(), Vec::new());
        for (lift, meets) in [(0.0, true), (thirty, false)] {
            let (at_f, at_i) = self.read(&self.f.carrier, lift);
            for (lane, r) in [("f64", at_f), ("Interval", at_i)] {
                let what = format!(
                    "{}{} at {lane}",
                    self.what,
                    if meets { "" } else { ", 30ε apart," }
                );
                match r {
                    Ok(pts) if meets && pts.iter().any(|q| (*q - self.at).norm() <= e) => {}
                    Ok(pts) if !meets && pts.is_empty() => {}
                    Ok(pts) => out.push(format!(
                        "{what}: met at {pts:?}, owed {}",
                        if meets {
                            format!("a meeting within {e:e} of {:?}", self.at)
                        } else {
                            "none".to_owned()
                        }
                    )),
                    Err(fault) => {
                        let key = listed(self.family, self.f, lane, !meets, &fault);
                        match key.and_then(|k| REFUSING.iter().find(|l| l.0 == k)) {
                            Some(l) => met.push(l.0),
                            None => out.push(format!(
                                "{what}: refused, {}, a pose REFUSING does not list: {}",
                                brief(&fault),
                                key.map_or_else(|| format!("{fault:?}"), |k| format!("{k:?}"))
                            )),
                        }
                    }
                }
            }
        }
        (out, met)
    }
}

/// **The poses that refuse, owed nothing, each with its reason.** Every
/// other pose of these rows, at every lane and band listed here (1e-6,
/// 1e-9 and the least ε), must answer rightly; a run at another band reads no
/// list, so every refusal there is red. A listed pose that answers is red
/// too ([`all_listed_met`]): the list is the census of the rows'
/// refusals, not a pass for them. No listed pose is a wrong answer; the
/// readings that refuse are the P2 row's
/// (`work/oneround/an-arc-held-pairs-new-refusals-at-interval-and-at-a-coplanar-touch.md`).
const REFUSING: &[(Listed, &str)] = &[
    (
        (
            "least",
            "circle across",
            1e6,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "circle across",
            1e6,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "circle across",
            1e6,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "circle across",
            1e6,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "circle across",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "circle across",
            1e9,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "circle across",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "circle across",
            1e9,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "circle across",
            1e6,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "circle across",
            1e6,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "circle across",
            1e6,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "circle across",
            1e6,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "circle across",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "circle across",
            1e9,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "circle across",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "circle across",
            1e9,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "circle across",
            1e6,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "circle across",
            1e6,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "circle across",
            1e6,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "circle across",
            1e6,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "circle across",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "circle across",
            1e9,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "circle across",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "circle across",
            1e9,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e6,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e6,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e6,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e6,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e9,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e9,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-9",
            "in-plane circle",
            1e6,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-9",
            "in-plane circle",
            1e6,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-9",
            "in-plane circle",
            1e6,
            true,
            5.0,
            "Interval",
            false,
            "curve_carrier_gap",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-9",
            "in-plane circle",
            1e9,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-9",
            "in-plane circle",
            1e9,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-9",
            "in-plane circle",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-9",
            "in-plane circle",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-6",
            "in-plane circle",
            1e9,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-6",
            "in-plane circle",
            1e9,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "line through",
            1e6,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "line through",
            1e6,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "line through",
            1e6,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_walk_pair_gap",
        ),
        UNREAD,
    ),
    (
        (
            "least",
            "line through",
            1e9,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "line through",
            1e9,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "line through",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_walk_pair_gap",
        ),
        UNREAD,
    ),
    (
        (
            "1e-9",
            "line through",
            1e6,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "1e-9",
            "line through",
            1e6,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "1e-9",
            "line through",
            1e9,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "1e-9",
            "line through",
            1e9,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "1e-6",
            "line through",
            1e9,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "1e-6",
            "line through",
            1e9,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "piercing line",
            1e6,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "piercing line",
            1e6,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "piercing line",
            1e6,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "piercing line",
            1e6,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "piercing line",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "piercing line",
            1e9,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "piercing line",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "piercing line",
            1e9,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "piercing line",
            1e6,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "piercing line",
            1e6,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "piercing line",
            1e6,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "piercing line",
            1e6,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "piercing line",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "piercing line",
            1e9,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "piercing line",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "piercing line",
            1e9,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "piercing line",
            1e6,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "piercing line",
            1e6,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "piercing line",
            1e6,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "piercing line",
            1e6,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "piercing line",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "piercing line",
            1e9,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "piercing line",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "piercing line",
            1e9,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "small ellipse",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "Tangency",
        ),
        UNREAD,
    ),
    (
        (
            "1e-6",
            "small ellipse",
            1e9,
            true,
            0.3,
            "f64",
            false,
            "Tangency",
        ),
        UNREAD,
    ),
    (
        (
            "1e-6",
            "small ellipse",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "Tangency",
        ),
        UNREAD,
    ),
    (
        (
            "1e-6",
            "small ellipse",
            1e9,
            true,
            5.0,
            "f64",
            false,
            "Tangency",
        ),
        UNREAD,
    ),
    (
        (
            "least",
            "two across planes",
            1e6,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "two across planes",
            1e6,
            true,
            0.3,
            "Interval",
            true,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "two across planes",
            1e6,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "two across planes",
            1e6,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "two across planes",
            1e6,
            true,
            5.0,
            "Interval",
            true,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "two across planes",
            1e6,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "two across planes",
            1e6,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "two across planes",
            1e6,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "two across planes",
            1e6,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "two across planes",
            1e6,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "two across planes",
            1e6,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "two across planes",
            1e6,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "two across planes, slow",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "two across planes, slow",
            1e9,
            true,
            0.3,
            "Interval",
            true,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "two across planes, slow",
            1e9,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "two across planes, slow",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "two across planes, slow",
            1e9,
            true,
            5.0,
            "Interval",
            true,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "two across planes, slow",
            1e9,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "two across planes, slow",
            1e9,
            true,
            5.0,
            "f64",
            true,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "two across planes, slow",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "two across planes, slow",
            1e9,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "two across planes, slow",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "two across planes, slow",
            1e9,
            true,
            5.0,
            "Interval",
            true,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "two across planes, slow",
            1e9,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-9",
            "two across planes, slow",
            1e9,
            true,
            5.0,
            "f64",
            true,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "two across planes, slow",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "two across planes, slow",
            1e9,
            true,
            0.3,
            "Interval",
            true,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "two across planes, slow",
            1e9,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "two across planes, slow",
            1e9,
            true,
            0.3,
            "f64",
            true,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "two across planes, slow",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "two across planes, slow",
            1e9,
            true,
            5.0,
            "Interval",
            true,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "two across planes, slow",
            1e9,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "1e-6",
            "two across planes, slow",
            1e9,
            true,
            5.0,
            "f64",
            true,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "two in one plane",
            1e6,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "two in one plane",
            1e6,
            false,
            0.3,
            "Interval",
            true,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "two in one plane",
            1e6,
            false,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        UNREAD,
    ),
    (
        (
            "least",
            "two in one plane",
            1e6,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "two in one plane",
            1e6,
            false,
            5.0,
            "Interval",
            true,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "two in one plane",
            1e6,
            false,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        UNREAD,
    ),
    (
        (
            "least",
            "two in one plane",
            1e6,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "two in one plane",
            1e6,
            true,
            0.3,
            "Interval",
            true,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "two in one plane",
            1e6,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_swing",
        ),
        UNREAD,
    ),
    (
        (
            "least",
            "two in one plane",
            1e6,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "two in one plane",
            1e6,
            true,
            5.0,
            "Interval",
            true,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "two in one plane",
            1e6,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_swing",
        ),
        UNREAD,
    ),
    (
        (
            "least",
            "two in one plane",
            1e9,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "two in one plane",
            1e9,
            false,
            0.3,
            "Interval",
            true,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "two in one plane",
            1e9,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "two in one plane",
            1e9,
            false,
            5.0,
            "Interval",
            true,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "two in one plane",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "two in one plane",
            1e9,
            true,
            0.3,
            "Interval",
            true,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "two in one plane",
            1e9,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        UNREAD,
    ),
    (
        (
            "least",
            "two in one plane",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "two in one plane",
            1e9,
            true,
            5.0,
            "Interval",
            true,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "two in one plane",
            1e9,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        UNREAD,
    ),
    (
        (
            "1e-9",
            "two in one plane",
            1e6,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-9",
            "two in one plane",
            1e6,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-9",
            "two in one plane",
            1e6,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-9",
            "two in one plane",
            1e9,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-9",
            "two in one plane",
            1e9,
            false,
            0.3,
            "Interval",
            true,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-9",
            "two in one plane",
            1e9,
            false,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        UNREAD,
    ),
    (
        (
            "1e-9",
            "two in one plane",
            1e9,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-9",
            "two in one plane",
            1e9,
            false,
            5.0,
            "Interval",
            true,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-9",
            "two in one plane",
            1e9,
            false,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        UNREAD,
    ),
    (
        (
            "1e-9",
            "two in one plane",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-9",
            "two in one plane",
            1e9,
            true,
            0.3,
            "Interval",
            true,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-9",
            "two in one plane",
            1e9,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_swing",
        ),
        UNREAD,
    ),
    (
        (
            "1e-9",
            "two in one plane",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-9",
            "two in one plane",
            1e9,
            true,
            5.0,
            "Interval",
            true,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-9",
            "two in one plane",
            1e9,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_swing",
        ),
        UNREAD,
    ),
    (
        (
            "1e-6",
            "two in one plane",
            1e9,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-6",
            "two in one plane",
            1e9,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_swing",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-6",
            "two in one plane",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_carrier_straddle",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-6",
            "two in one plane",
            1e9,
            true,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        UNREAD,
    ),
    (
        (
            "1e-6",
            "two in one plane",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_carrier_straddle",
        ),
        IN_PLANE,
    ),
    (
        (
            "1e-6",
            "two in one plane",
            1e9,
            true,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        UNREAD,
    ),
    (
        (
            "least",
            "vertex line",
            1e6,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "vertex line",
            1e6,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "vertex line",
            1e6,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "vertex line",
            1e6,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "vertex line",
            1e9,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "vertex line",
            1e9,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "vertex line",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "vertex line",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "1e-9",
            "vertex line",
            1e6,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "1e-9",
            "vertex line",
            1e6,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "1e-9",
            "vertex line",
            1e6,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "1e-9",
            "vertex line",
            1e6,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "1e-9",
            "vertex line",
            1e9,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "1e-9",
            "vertex line",
            1e9,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "1e-9",
            "vertex line",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "1e-9",
            "vertex line",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "1e-6",
            "vertex line",
            1e9,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "1e-6",
            "vertex line",
            1e9,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "1e-6",
            "vertex line",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "1e-6",
            "vertex line",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e6,
            false,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e6,
            false,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e6,
            true,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e6,
            true,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e9,
            false,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e9,
            false,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e9,
            true,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e9,
            true,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e6,
            false,
            0.3,
            "Interval",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e6,
            false,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e6,
            false,
            5.0,
            "Interval",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e6,
            false,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e6,
            true,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e6,
            true,
            5.0,
            "Interval",
            false,
            "curve_carrier_gap",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e6,
            true,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e9,
            false,
            0.3,
            "Interval",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e9,
            false,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e9,
            false,
            5.0,
            "Interval",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e9,
            false,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e9,
            true,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e9,
            true,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-6",
            "in-plane circle",
            1e6,
            false,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-6",
            "in-plane circle",
            1e6,
            false,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-6",
            "in-plane circle",
            1e6,
            true,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-6",
            "in-plane circle",
            1e6,
            true,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-6",
            "in-plane circle",
            1e9,
            false,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-6",
            "in-plane circle",
            1e9,
            false,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-6",
            "in-plane circle",
            1e9,
            true,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-6",
            "in-plane circle",
            1e9,
            true,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-6",
            "small ellipse",
            1e6,
            false,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-6",
            "small ellipse",
            1e6,
            false,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-6",
            "small ellipse",
            1e6,
            true,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-6",
            "small ellipse",
            1e6,
            true,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-6",
            "small ellipse",
            1e9,
            false,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-6",
            "small ellipse",
            1e9,
            false,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-6",
            "two in one plane",
            1e6,
            false,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-6",
            "two in one plane",
            1e6,
            false,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-6",
            "two in one plane",
            1e6,
            true,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-6",
            "two in one plane",
            1e6,
            true,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-6",
            "two in one plane",
            1e9,
            false,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-6",
            "two in one plane",
            1e9,
            false,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-9",
            "in-plane circle",
            1e6,
            false,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-9",
            "in-plane circle",
            1e6,
            false,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-9",
            "in-plane circle",
            1e6,
            true,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-9",
            "in-plane circle",
            1e6,
            true,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-9",
            "in-plane circle",
            1e9,
            false,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-9",
            "in-plane circle",
            1e9,
            false,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-9",
            "in-plane circle",
            1e9,
            true,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-9",
            "in-plane circle",
            1e9,
            true,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-9",
            "small ellipse",
            1e6,
            false,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-9",
            "small ellipse",
            1e6,
            false,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-9",
            "small ellipse",
            1e6,
            true,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-9",
            "small ellipse",
            1e6,
            true,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-9",
            "small ellipse",
            1e9,
            false,
            0.3,
            "Interval",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-9",
            "small ellipse",
            1e9,
            false,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-9",
            "small ellipse",
            1e9,
            false,
            5.0,
            "Interval",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-9",
            "small ellipse",
            1e9,
            false,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-9",
            "small ellipse",
            1e9,
            true,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-9",
            "small ellipse",
            1e9,
            true,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-9",
            "two in one plane",
            1e6,
            false,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-9",
            "two in one plane",
            1e6,
            false,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-9",
            "two in one plane",
            1e6,
            true,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "1e-9",
            "two in one plane",
            1e6,
            true,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "circle across",
            1e6,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "circle across",
            1e6,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "circle across",
            1e6,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "circle across",
            1e6,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "circle across",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "circle across",
            1e9,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "circle across",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "circle across",
            1e9,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e6,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e6,
            false,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e6,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e6,
            false,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e6,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e6,
            true,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e6,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e6,
            true,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e9,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e9,
            false,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e9,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e9,
            false,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e9,
            true,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_coplanar_sub_side",
        ),
        IN_PLANE,
    ),
    (
        (
            "least",
            "in-plane circle",
            1e9,
            true,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "line through",
            1e6,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "line through",
            1e6,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "line through",
            1e6,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_walk_pair_gap",
        ),
        UNREAD,
    ),
    (
        (
            "least",
            "line through",
            1e9,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "line through",
            1e9,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "line through",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_walk_pair_gap",
        ),
        UNREAD,
    ),
    (
        (
            "least",
            "piercing line",
            1e6,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "piercing line",
            1e6,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "piercing line",
            1e6,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "piercing line",
            1e6,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "piercing line",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "piercing line",
            1e9,
            true,
            0.3,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "piercing line",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "piercing line",
            1e9,
            true,
            5.0,
            "f64",
            false,
            "curve_pair_pose_basin",
        ),
        TIP,
    ),
    (
        (
            "least",
            "small ellipse",
            1e6,
            false,
            0.3,
            "Interval",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e6,
            false,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e6,
            false,
            5.0,
            "Interval",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e6,
            false,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e6,
            true,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e6,
            true,
            5.0,
            "Interval",
            false,
            "curve_carrier_gap",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e6,
            true,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e9,
            false,
            0.3,
            "Interval",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e9,
            false,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e9,
            false,
            5.0,
            "Interval",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e9,
            false,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e9,
            true,
            0.3,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "small ellipse",
            1e9,
            true,
            5.0,
            "f64",
            false,
            "curve_carrier_straddle",
        ),
        FOOT_REACH,
    ),
    (
        (
            "least",
            "vertex line",
            1e6,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "vertex line",
            1e6,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "vertex line",
            1e6,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "vertex line",
            1e6,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "vertex line",
            1e9,
            false,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "vertex line",
            1e9,
            false,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "vertex line",
            1e9,
            true,
            0.3,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
    (
        (
            "least",
            "vertex line",
            1e9,
            true,
            5.0,
            "Interval",
            false,
            "curve_pair_pose_level_arc",
        ),
        LEVEL_ARC,
    ),
];

/// A foot on a carrier of semi-axis 1e6 m and more, which lies past the
/// session box (`geom::one_foot`). At `f64` the curve pair's foot holds
/// only a band, so it is posed against the box standing in for the run's
/// rounding reach `R`, and is shallow: its bracket's ends are decided past
/// the band, its reach about twice the escalation, and the gap read for
/// every candidate passes the zero while the lower bound is in it.
/// Conservative, not wrong; `R` is owed to this path
/// (`work/scalar/the-run-s-rounding-reach-reaches-the-band-only-foot-readers.md`).
/// At `Interval` the proved bracket is a few units in the last place of
/// its parameter, which at that speed reach past the zero.
pub(super) const FOOT_REACH: &str = "a carrier past the session box: the band-only foot poses against the box and is shallow, \
     or its proved bracket's ulps reach past the zero at its speed";

/// The thin section's tip at the anchor, about a metre in curvature
/// radius: the polish's basin meter refuses a pose of that shape, and the
/// same locus held at its centre refuses the circle across alike (at
/// 1e-6, where the two are one locus to a tenth of the band).
pub(super) const TIP: &str = "the polish's basin on a tip about a metre in radius";

/// The line door's `|R| ≤ e` arc at `Interval`: its width's enclosure,
/// read up `θ` within a turn, reaches half a turn.
pub(super) const LEVEL_ARC: &str = "the Interval arc's width enclosure reaches half a turn";

/// A pair in one plane at `Interval`: each conic's height over the other's
/// plane is zero by construction, its enclosure straddles the band's zero,
/// and the swing, the coplanar subdivision's side or a carrier's gap
/// there is not decided.
pub(super) const IN_PLANE: &str =
    "a pair in one plane at Interval: its zero height's enclosure straddles the zero";

/// A refusal this unit has not traced to a cause: refused, never wrong,
/// and listed so that any change to it is seen.
pub(super) const UNREAD: &str = "not traced: refused, never wrong";

/// **A pose the rows list as refusing**: the band's zero, the family, the
/// section's `a`, whether it is the thin one, the metres of arc, the
/// lane, whether it is the twin `30ε` apart, and the row the refusal
/// names (a meter's row, a gap decision's predicate, or `Tangency`).
type Listed = (
    &'static str,
    &'static str,
    f64,
    bool,
    f64,
    &'static str,
    bool,
    &'static str,
);

/// The key a refusal at this pose reads as, `None` for a fault (a
/// desync, a contradiction), which no list excuses.
fn listed(
    family: &'static str,
    f: &Near,
    lane: &'static str,
    twin: bool,
    fault: &MeetFault,
) -> Option<Listed> {
    let row = match fault {
        MeetFault::Unsettled(crate::roots::Unsettled::Tangency) => Some("Tangency"),
        MeetFault::Escalated(_) | MeetFault::Touch(_) | MeetFault::Unsettled(_) => named(fault),
        _ => None,
    }?;
    Some((
        band_row(),
        family,
        f.a,
        f.b < 0.1 * f.a,
        f.s,
        lane,
        twin,
        row,
    ))
}

/// Every listed refusal of `family` at this run's band was met: a pose
/// that answers now is taken off the list.
fn all_listed_met(family: &str, met: &[Listed]) {
    let stale: Vec<_> = REFUSING
        .iter()
        .filter(|l| l.0.1 == family && l.0.0 == band_row() && !met.contains(&l.0))
        .collect();
    assert!(
        stale.is_empty(),
        "listed as refusing, but answered: {stale:?}"
    );
}

/// Every pose's failures, red together.
fn all_green(failures: Vec<String>) {
    assert!(
        failures.is_empty(),
        "{} failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// **The reproduction**: a line through a point of the ellipse, in its
/// plane, square to the arc, meets it there; and lifted `30ε` off the
/// plane it does not. The base answered `Ok` with no meeting from `a =
/// 1e6` at `1e-12` and at `1e9` at `1e-9`: the router read the line's
/// height above the plane from the derived centre.
#[test]
fn a_line_through_a_point_of_an_arc_held_ellipse_meets_it() {
    let (mut failed, mut met) = (Vec::new(), Vec::new());
    for f in poses() {
        let line = |lift: f64| {
            Curve3::line(
                f.p - f.d * (2.0 * f.r) + f.n * lift,
                geom_core::UnitVec3::checked(f.d),
            )
        };
        let (bad, hit) = Case {
            f: &f,
            family: "line through",
            what: f.what(),
            witness: line,
            wspan: (0.0, 4.0 * f.r),
            espan: f.span,
            ellipse_first: false,
            at: f.p,
        }
        .check();
        failed.extend(bad);
        met.extend(hit);
    }
    all_green(failed);
    all_listed_met("line through", &met);
}

/// **A unit circle through a point of the ellipse, across its plane**,
/// meets it there, and moved `30ε` along the pair's common normal it
/// does not. The base answered `Ok` with no meeting from `a = 1e8` at
/// `1e-9`: each conic's height above the other's plane was read from
/// the centres, and the window from the derived one.
#[test]
fn a_circle_through_a_point_of_an_arc_held_ellipse_meets_it() {
    let (mut failed, mut met) = (Vec::new(), Vec::new());
    for f in poses() {
        let w = (f.d * 0.7_f64.cos() + f.n * 0.7_f64.sin()).normalize();
        let normal = (f.tan * 0.5_f64.sin() + w * 0.5_f64.cos()).normalize();
        let in_plane = normal.cross(w.cross(f.tan)).normalize();
        let common = f.tan.cross(normal.cross(in_plane)).normalize();
        let circle = |off: f64| {
            Curve3::circle(
                f.p - in_plane * f.r + common * off,
                normal,
                geom_core::Size::fixture(f.r),
                in_plane,
            )
        };
        let (bad, hit) = Case {
            f: &f,
            family: "circle across",
            what: f.what(),
            witness: circle,
            wspan: (-1.0, 1.0),
            espan: f.span,
            ellipse_first: true,
            at: f.p,
        }
        .check();
        failed.extend(bad);
        met.extend(hit);
    }
    all_green(failed);
    all_listed_met("circle across", &met);
}

/// **A line piercing the plane through a point of the arc, 30° off the
/// plane, meets it**, and moved `30ε` off the arc does not. The base
/// answered `Ok` with no meeting (`curve_pair_pose_clear`: the polish's
/// clearance read about the derived centre).
#[test]
fn a_line_piercing_the_plane_through_a_point_of_the_arc_meets_it() {
    let g = 30.0_f64.to_radians();
    let (mut failed, mut met) = (Vec::new(), Vec::new());
    for f in poses() {
        let dir = (f.d * g.cos() + f.n * g.sin()).normalize();
        let line = |at: Point3<f64>| {
            Curve3::line(at - dir * (2.0 * f.r), geom_core::UnitVec3::checked(dir))
        };
        let (bad, hit) = Case {
            f: &f,
            family: "piercing line",
            what: f.what(),
            witness: |by: f64| line(f.p + f.d * (by / g.sin())),
            wspan: (0.0, 4.0 * f.r),
            espan: f.span,
            ellipse_first: false,
            at: f.p,
        }
        .check();
        failed.extend(bad);
        met.extend(hit);
    }
    all_green(failed);
    all_listed_met("piercing line", &met);
}

/// **A line along the major axis out through the anchor vertex meets it
/// there**, and one starting `30ε` outside the vertex does not. The base
/// read the conic's extent on the line from its derived centre
/// (`curve_pair_pose_gap`, `curve_pair_pose_parallel`).
#[test]
fn a_line_out_through_the_anchor_vertex_meets_it() {
    let thirty = 30.0 * band().zero();
    let (mut failed, mut met) = (Vec::new(), Vec::new());
    for f in poses() {
        let (vertex, u) = (f.e.point_at(0.0), f.e.plane_basis().0);
        let half = 10.0 * f.r / f.b;
        let line = |start: Point3<f64>| Curve3::line(start, geom_core::UnitVec3::checked(u));
        let (bad, hit) = Case {
            f: &f,
            family: "vertex line",
            what: f.what(),
            witness: |by: f64| line(vertex + u * (2.0 * by - thirty)),
            wspan: (0.0, 2.0 * f.r),
            espan: (-half, half),
            ellipse_first: false,
            at: vertex,
        }
        .check();
        failed.extend(bad);
        met.extend(hit);
    }
    all_green(failed);
    all_listed_met("vertex line", &met);
}

/// **A unit circle in the ellipse's plane crossing the arc meets it**,
/// where a Newton solve of the circle's own equation along the arc puts
/// the crossing, and lifted `30ε` off the plane does not. The base read
/// each conic's height above the other's plane from the centres
/// (`curve_pair_pose_plane_apart`, `Pose::Apart`).
#[test]
fn a_circle_in_the_plane_crossing_the_arc_meets_it() {
    let (mut failed, mut met) = (Vec::new(), Vec::new());
    for f in poses() {
        let centre = f.p + f.tan * (0.6 * f.r);
        let circle = |lift: f64| {
            Curve3::circle(
                centre + f.n * lift,
                f.n,
                geom_core::Size::fixture(f.r),
                -f.tan,
            )
        };
        let at = f.crossing(|q| (q - centre).norm() - f.r, f.theta - 0.4 * f.r / f.b);
        let (bad, hit) = Case {
            f: &f,
            family: "in-plane circle",
            what: f.what(),
            witness: circle,
            wspan: (-1.0, 1.0),
            espan: f.span,
            ellipse_first: false,
            at,
        }
        .check();
        failed.extend(bad);
        met.extend(hit);
    }
    all_green(failed);
    all_listed_met("in-plane circle", &met);
}

/// **A small ellipse held at its centre, in the plane and crossing the
/// arc, meets it** where a Newton solve of its own level along the arc
/// puts the crossing, and lifted `30ε` does not. The base read the
/// constant from the derived centre, and the coplanar subdivision's
/// residual about it (`curve_pair_coplanar_sub_clear`).
#[test]
fn a_small_ellipse_in_the_plane_crossing_the_arc_meets_it() {
    let (mut failed, mut met) = (Vec::new(), Vec::new());
    for f in poses() {
        let centre = f.p + f.tan * (1.2 * f.r);
        let (u, w) = (-f.tan, f.n.cross(-f.tan));
        let small = |lift: f64| {
            Curve3::Ellipse(Ellipse::new(
                geom::Frame::new(centre + f.n * lift, f.n, -f.tan),
                geom_core::Size::fixture(2.0 * f.r),
                geom_core::Size::fixture(f.r),
            ))
        };
        let level = |q: Point3<f64>| {
            let r = q - centre;
            ((r.dot(u) / 2.0).powi(2) + r.dot(w).powi(2)).sqrt() - f.r
        };
        let at = f.crossing(level, f.theta - 0.8 * f.r / f.b);
        let (bad, hit) = Case {
            f: &f,
            family: "small ellipse",
            what: f.what(),
            witness: small,
            wspan: (-1.0, 1.0),
            espan: f.span,
            ellipse_first: false,
            at,
        }
        .check();
        failed.extend(bad);
        met.extend(hit);
    }
    all_green(failed);
    all_listed_met("small ellipse", &met);
}

/// **Two arc-held ellipses of one size through one point meet there**,
/// in one plane and across planes, and moved `30ε` apart do not. In one
/// plane the base read the constant with a derived centre on both sides;
/// across planes the window and the root gap.
#[test]
fn two_arc_held_ellipses_through_one_point_meet() {
    two_arc_held(false);
}

/// **The pose the row above leaves out**: across planes on the thin
/// section at `a = 1e9`, whose twin `30ε` apart the `Interval` lane reads
/// for about 70 s at `1e-6` before refusing on `curve_pair_pose_basin`
/// (the centre-held twin refuses on the same row in 0.2 s):
/// `work/oneround/an-interval-meeting-of-two-thin-arc-held-ellipses-spends-a-minute-to-refuse.md`.
/// In the slow set of `.config/nextest.toml`, which the nightly runs.
#[test]
fn two_thin_far_arc_held_ellipses_across_planes_meet() {
    two_arc_held(true);
}

fn two_arc_held(slow: bool) {
    use geom_core::Affine3;
    let (mut failed, mut met) = (Vec::new(), Vec::new());
    for f in poses() {
        for (name, about) in [("in one plane", f.n), ("across planes", f.d)] {
            let far_thin = f.a > 1e8 && f.b < 1e5 && name == "across planes";
            if slow != far_thin {
                continue;
            }
            let family = match (name, far_thin) {
                ("in one plane", _) => "two in one plane",
                (_, false) => "two across planes",
                (_, true) => "two across planes, slow",
            };
            let m = Affine3::rotation_about_axis(f.p, about, 0.7);
            let turned_tan = m.transform_vec(f.tan);
            let apart = if name == "in one plane" {
                f.n
            } else {
                f.tan.cross(turned_tan).normalize()
            };
            let turned = |by: f64| {
                Curve3::Ellipse(Ellipse::anchored(
                    m.transform_point(Point3::new(ANCHOR.0, ANCHOR.1, ANCHOR.2)) + apart * by,
                    m.transform_vec(v(AXIS)),
                    m.transform_vec(v(TOWARD)),
                    geom_core::Size::fixture(f.a),
                    geom_core::Size::fixture(f.b),
                ))
            };
            let (bad, hit) = Case {
                f: &f,
                family,
                what: format!("{}, {name}", f.what()),
                witness: turned,
                wspan: f.span,
                espan: f.span,
                ellipse_first: false,
                at: f.p,
            }
            .check();
            failed.extend(bad);
            met.extend(hit);
        }
    }
    all_green(failed);
    let families: &[&str] = if slow {
        &["two across planes, slow"]
    } else {
        &["two in one plane", "two across planes"]
    };
    for family in families {
        all_listed_met(family, &met);
    }
}

/// **Two arc-held ellipses of one size in one plane, turned about a
/// shared point, meet there at `f64`**: the suspects' family G at
/// `a` = 1e8, fat, at 0, 0.3 and −3 m of arc. Their stored frames tilt by
/// about `u`, so the pair's swing is about `u·a` and `conic_conic` reads
/// it across planes. With the belly's nearer extreme beside the height's
/// far one in `Over` (two models, parting by about `u·a`, as much as the
/// swing) the roots were off and the polish refused on
/// `curve_pair_pose_basin` at 1e-12 (the review's m1), and do again
/// at the least ε; main reads all three wrongly. At 1e-9 the swing is in the band's gap and escalates.
/// At 1e-6 the carrier past the session box reads the foot
/// conservatively ([`FOOT_REACH`]) and the meeting refuses on the
/// straddle.
#[test]
fn two_arc_held_ellipses_in_one_plane_meet_where_they_are_turned_at_f64() {
    use geom_core::Affine3;
    let (a, b) = (1e8, 0.3e8);
    let e = section(a, b);
    let ce = Curve3::Ellipse(e);
    let n = e.axis();
    let mut failed = Vec::new();
    for s in [0.0, 0.3, -3.0] {
        let theta = s / b;
        let p = e.point_at(theta);
        let half = 10.0 / b;
        let span = (theta - half, theta + half);
        let m = Affine3::rotation_about_axis(p, n, 0.7);
        let other = Curve3::Ellipse(Ellipse::anchored(
            m.transform_point(Point3::new(ANCHOR.0, ANCHOR.1, ANCHOR.2)),
            m.transform_vec(v(AXIS)),
            m.transform_vec(v(TOWARD)),
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
        ));
        let (at, _) = read(&ce, span, &other, span);
        let swing_gap = band().zero() == 1e-9;
        match at {
            Ok(pts) if pts.len() == 1 && (pts[0] - p).norm() <= band().escalate() => {}
            Err(ref f) if swing_gap && named(f) == Some("curve_pair_pose_swing") => {}
            // At 1e-6 the carrier, 1e8 m across, lies past the session
            // box: the pair's band-only foot poses against the box and
            // is shallow, and the meeting point reads the straddle of its
            // gap and reach. Conservative; `R` is owed to this path
            // (`FOOT_REACH`).
            Err(ref f) if band().zero() == 1e-6 && named(f) == Some("curve_carrier_straddle") => {}
            // At the least ε (1.37e-12, a band 1.37× the 1e-12 this row
            // was fixed at) the polish refuses on the basin again, on
            // main as here: the two models part by about `u·a`, which
            // that band no longer clears.
            Err(ref f) if band_row() == "least" && named(f) == Some("curve_pair_pose_basin") => {}
            other => failed.push(format!(
                "s = {s}: {}",
                match other {
                    Ok(pts) => format!(
                        "{} meetings, {:?} off",
                        pts.len(),
                        pts.iter().map(|q| (*q - p).norm()).collect::<Vec<_>>()
                    ),
                    Err(f) => brief(&f),
                }
            )),
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// **At `Interval` a window part not decided empty is read**: a unit
/// circle across a mid-sized arc-held ellipse a half or two radians from
/// its anchor, where the root's enclosure is wider than its arc. The
/// window passed over a part whose width straddled zero and answered `Ok`
/// with no meeting; now it meets or refuses.
#[test]
fn an_interval_window_reads_a_part_it_has_not_decided_empty() {
    let band = band();
    let i = <Interval as Real>::from_f64;
    for (a, theta) in [(1e4, 0.5), (1e6, 2.0)] {
        let e = section(a, 0.3 * a);
        let carrier = Curve3::Ellipse(e).map_scalar(geom_core::lift::Stated(i));
        {
            let p = e.point_at(theta);
            let tan = e.derivative_at(theta).normalize();
            let across = e.axis().cross(tan).normalize();
            let w = (across * 0.7_f64.cos() + e.axis() * 0.7_f64.sin()).normalize();
            let in_plane = tan.cross(w.cross(tan)).normalize();
            let circle = Curve3::circle(p - in_plane, tan, geom_core::Size::fixture(1.0), in_plane)
                .map_scalar(geom_core::lift::Stated(i));
            let got = meet(
                &Span::new(&carrier, (i(theta - 0.1), i(theta + 0.1))),
                &Span::new(&circle, (i(-1.0), i(1.0))),
                band,
            );
            assert!(
                !matches!(&got, Ok(m) if m.points.is_empty() && m.shared.is_none()),
                "a = {a:e}, θ = {theta}: a circle through the ellipse's point read apart at Interval"
            );
        }
    }
}

/// **`OnSurface::under` reads a line of the edge's own plane as in it**,
/// a line `30ε` above it as not, and a line piercing it at 30° as one
/// root at the arc's point. The base stated the plane through the derived
/// centre: `Roots([])` in it, `InPlane` `30ε` above at `a = 1e7`, and the
/// piercing root `1.2e-7` m off at `1e9`.
#[test]
fn an_arc_held_edges_plane_reads_a_line_against_it() {
    use super::on_surface::{Charted, CoSurface, OnSurface, SurfaceCurve};
    let thirty = 30.0 * band().zero();
    for a in [1e6, 1e7, 1e9] {
        let f = near(a);
        let key = crate::SurfaceKey::default();
        let edge = OnSurface::edge(key, &f.carrier, f.span);
        let under = |origin: Point3<f64>, normal: Vec3<f64>, along: Vec3<f64>| {
            let chart = Charted::held(
                key,
                geom::Surface::Plane {
                    frame: geom::Frame::new(origin, normal, along),
                },
            );
            let line = SurfaceCurve::u_line(&chart, geom_core::Point2::new(0.0, 0.0)).unwrap();
            edge.under(&line.carrier(), (0.0, 4.0), false, band())
        };
        let lies = under(f.p, f.n, f.d);
        assert!(
            matches!(lies, Ok(CoSurface::InPlane)),
            "a = {a:e}, in the plane: {lies:?}"
        );
        let above = under(f.p + f.n * thirty, f.n, f.d);
        assert!(
            matches!(&above, Ok(CoSurface::Roots(r)) if r.is_empty()),
            "a = {a:e}, 30ε above: {above:?}"
        );
        let g = 30.0_f64.to_radians();
        let through = (f.d * g.cos() + f.n * g.sin()).normalize();
        let pierce = under(f.p - through * 2.0, f.tan, through);
        assert!(
            matches!(&pierce, Ok(CoSurface::Roots(r)) if r.len() == 1
                && (r[0].place.point() - f.p).norm() <= band().escalate()),
            "a = {a:e}, piercing at 30°: {pierce:?}"
        );
    }
}

/// **The plane door reads an arc-held ellipse's own plane as its plane**,
/// and the plane `30ε` above it as missed. The base read the conic's
/// height against the plane from its derived centre and answered
/// `Roots([])` for its own plane from `a = 1e9` at `1e-9`, `1e7` at
/// `1e-12`. The parallel gate reads the height's own extremes: read
/// through the belly, which takes the stored seam as it lies (`u·a` off
/// the stated plane), the plane `30ε` above refused at `a = 1e7` and
/// `1e9` at `1e-12`.
#[test]
fn the_plane_door_reads_an_arc_held_ellipses_own_plane() {
    use crate::curve_face::plane_crossing::tests::{Meet, on_plane};
    let thirty = 30.0 * band().zero();
    for a in [1e7, 1e9] {
        let f = near(a);
        let lane = |lift: f64| {
            on_plane(
                &f.carrier,
                f.span.0,
                f.span.1,
                &(f.e.point_at(0.0) + f.n * lift, f.n),
                band(),
            )
        };
        let own = lane(0.0);
        assert!(
            matches!(own, Meet::InPlane),
            "a = {a:e}, its own plane: {own:?}"
        );
        let above = lane(thirty);
        assert!(
            matches!(above, Meet::Miss),
            "a = {a:e}, 30ε above: {above:?}"
        );
    }
}

/// **The plane door reads a plane grazing an arc-held ellipse at its
/// anchor as one root on the graze's run there**, the ellipse on either
/// side of it, at
/// `f64` and at `Interval`; and the same plane moved `30ε` off the arc,
/// away from it, as missed. The graze's side is read off the height's
/// extremes ([`geom::ConicPoly::extremes`]).
#[test]
fn the_plane_door_reads_a_plane_grazing_an_arc_held_ellipse() {
    use crate::curve_face::plane_crossing::tests::{Meet, on_plane};
    let band = band();
    let thirty = 30.0 * band.zero();
    let i = <Interval as Real>::from_f64;
    for a in [1e3, 1e6, 1e9] {
        let f = near(a);
        let vertex = f.e.point_at(0.0);
        let half = 10.0 / (0.3 * a);
        let lifted = f.carrier.map_scalar(geom_core::lift::Stated(i));
        // A graze's run: the arc within the escalation of the plane
        // about the vertex, `√(2e·ρ)`, `ρ = b²/a` the vertex's radius.
        let run = (2.0 * band.escalate() * (0.3 * a).powi(2) / a).sqrt() / (0.3 * a);
        for sign in [-1.0, 1.0] {
            // The ellipse lies on the side of `−u_ref` from its vertex.
            let n = f.e.plane_basis().0 * sign;
            let at = |off: f64| vertex + f.e.plane_basis().0 * off;
            let got = on_plane(&f.carrier, -half, half, &(at(0.0), n), band);
            assert!(
                matches!(&got, Meet::Roots(Ok(r))
                    if r.len() == 1 && r[0].abs() <= run),
                "a = {a:e}, normal {sign}·u: {got:?}"
            );
            let away = on_plane(&f.carrier, -half, half, &(at(thirty), n), band);
            assert!(
                matches!(&away, Meet::Miss),
                "a = {a:e}, normal {sign}·u, 30ε off: {away:?}"
            );
            let p = at(0.0);
            let got_i = on_plane(
                &lifted,
                i(-half),
                i(half),
                &(
                    Point3::new(i(p.x), i(p.y), i(p.z)),
                    Vec3::new(i(n.x), i(n.y), i(n.z)),
                ),
                band,
            );
            assert!(
                matches!(&got_i, Meet::Roots(Ok(r))
                    if r.len() == 1
                        && geom_core::Bounds::lo(r[0]) <= run
                        && -run <= geom_core::Bounds::hi(r[0])),
                "a = {a:e}, normal {sign}·u at Interval: {got_i:?}"
            );
        }
    }
}
