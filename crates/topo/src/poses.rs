//! **The poses a hand-built body's rows read it in** (test builds): a body
//! stated at coordinates of its own in each, one home for the turn and the
//! mirror they share.

use crate::polyhedron_by_euler_ops::P;

/// **Where a body is built**: each point stated at `place` and each
/// direction turned by `turn`, its linear part.
#[derive(Clone, Copy)]
pub(crate) struct Pose {
    pub(crate) name: &'static str,
    pub(crate) place: fn(P) -> P,
    pub(crate) turn: fn(P) -> P,
    /// A reflection: every face's cycle is run the other way, and every
    /// circle's normal turned about, so its parameter still runs along the
    /// stated arc.
    pub(crate) mirrored: bool,
}

/// 0.7 rad about `(1, 2, 3)`.
fn turn(w: P) -> P {
    let n = 14.0_f64.sqrt();
    let k = [1.0 / n, 2.0 / n, 3.0 / n];
    let (sin, cos) = geom_core::Real::sin_cos(0.7_f64);
    let dot = k[0] * w[0] + k[1] * w[1] + k[2] * w[2];
    let cross = [
        k[1] * w[2] - k[2] * w[1],
        k[2] * w[0] - k[0] * w[2],
        k[0] * w[1] - k[1] * w[0],
    ];
    core::array::from_fn(|i| w[i] * cos + cross[i] * sin + k[i] * dot * (1.0 - cos))
}

/// Across the plane through the origin with normal `(1, 2, 3)`.
fn mirror(w: P) -> P {
    let n = [1.0, 2.0, 3.0];
    let d = (0..3).map(|i| w[i] * n[i]).sum::<f64>() / 14.0;
    core::array::from_fn(|i| w[i] - 2.0 * d * n[i])
}

/// `p` moved by the linear map `by` about `c`.
fn about(c: P, by: fn(P) -> P, p: P) -> P {
    let w = by(core::array::from_fn(|i| p[i] - c[i]));
    core::array::from_fn(|i| c[i] + w[i])
}

/// The five poses, the first as built.
pub(crate) const POSES: [Pose; 5] = [
    Pose {
        name: "as built",
        place: |p| p,
        turn: |v| v,
        mirrored: false,
    },
    Pose {
        name: "turned about a generic axis",
        place: |p| about([0.3, -0.2, 0.1], turn, p),
        turn,
        mirrored: false,
    },
    Pose {
        name: "a hundred units out",
        place: |p| [p[0] + 100.0, p[1] - 100.0, p[2] + 100.0],
        turn: |v| v,
        mirrored: false,
    },
    Pose {
        name: "mirrored across a generic plane",
        place: |p| about([0.1, -0.2, 0.3], mirror, p),
        turn: mirror,
        mirrored: true,
    },
    Pose {
        name: "at non-dyadic coordinates",
        place: |p| [p[0] + 1.0 / 3.0, p[1] + 0.13, p[2] - 0.7],
        turn: |v| v,
        mirrored: false,
    },
];
