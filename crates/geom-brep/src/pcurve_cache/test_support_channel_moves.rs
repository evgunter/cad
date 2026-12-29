//! Test-only moves of a chart image's channel: a conic's height moved
//! held as it is ([`Channel::moved_along`], for this crate's rows and,
//! through `test-support`, its integration tests), a free channel's
//! coefficients moved in place (this crate's rows).

use super::Channel;
use geom::Curve3;
use geom_core::{Point3, Vec3};

impl Channel<f64> {
    /// A conic's channel moved by `dc + da·cos θ + db·sin θ` in `curve`'s
    /// own angle, held as it is: the `cos θ` and `sin θ` read off two of
    /// the curve's heights along the world axes (each `c + p·cos θ +
    /// q·sin θ`), the pair whose `(p, q)` are the least degenerate. For
    /// a row that perturbs a cone section's slant.
    #[allow(clippy::panic, reason = "a test helper refuses a misuse loudly")]
    pub fn moved_along(&mut self, curve: &Curve3<f64>, (dc, da, db): (f64, f64, f64)) {
        let Channel::Along(f) = *self else {
            panic!("moved_along moves a conic's channel")
        };
        let Some(conic) = curve.conic() else {
            panic!("moved_along reads a conic's heights")
        };
        let position = conic.position();
        let o = Point3::origin();
        let heights = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()]
            .map(|e| position.height(o, e))
            .map(|h| (h.shifted(-h.centre_constant()), h.pair()));
        let det = |i: usize, j: usize| {
            let ((_, (p1, q1)), (_, (p2, q2))) = (&heights[i], &heights[j]);
            *p1 * *q2 - *p2 * *q1
        };
        let (i, j) = [(0, 1), (0, 2), (1, 2)]
            .into_iter()
            .fold((0, 1), |best, (i, j)| {
                if det(i, j).abs() > det(best.0, best.1).abs() {
                    (i, j)
                } else {
                    best
                }
            });
        let d = det(i, j);
        let ((hi, (pi, qi)), (hj, (pj, qj))) = (&heights[i], &heights[j]);
        // cos θ = (q_j·H_i − q_i·H_j)/d, sin θ = (p_i·H_j − p_j·H_i)/d.
        let cos = hi.scaled(*qj / d).sum(&hj.scaled(-*qi / d));
        let sin = hj.scaled(*pi / d).sum(&hi.scaled(-*pj / d));
        *self = Channel::Along(f.sum(&cos.scaled(da)).sum(&sin.scaled(db)).shifted(dc));
    }

    /// A free channel's coefficients moved by `f`, for a row that
    /// perturbs them; a conic's channel is moved by
    /// [`Self::moved_along`] instead, held as it is.
    #[cfg(test)]
    #[allow(clippy::disallowed_methods)]
    pub(crate) fn with_coefficients(&mut self, f: impl FnOnce(&mut [f64; 4])) {
        assert!(
            !matches!(self, Channel::Along(_)),
            "a conic's channel is moved held as it is (moved_along)"
        );
        let mut k = self.coefficients();
        f(&mut k);
        let [c, a, b, l] = k;
        *self = Channel::Free { c, a, b, l };
    }
}
