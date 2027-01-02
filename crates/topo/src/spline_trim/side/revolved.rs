//! **What an analytic chart says of itself to the reader** ([`super`]): a
//! cylinder's of either kind, a cone's, a sphere's, a spheroid's, a torus's
//! or a spindle sheet's, whose first channel goes round the axis.
//!
//! An edge's image on one is a closed form or a projection of its carrier
//! ([`geom_brep::Pcurve`]), so a stretch of it is the image itself over a
//! stretch of its parameter: it is boxed by [`Pcurve::chart_box`], and
//! halved at the middle of that stretch.

use std::sync::Arc;

use geom::Surface;
use geom_brep::{ChartWindow, Pcurve};
use geom_core::{Decide, Point3, Real, Vec3};

use super::super::{Node, Piece, Rect, middle};
use super::{Chart, Stretch};

/// **A stretch of a chain on an analytic chart.**
#[derive(Clone, Debug)]
pub(in super::super) enum Drawn<S: Real> {
    /// Of an edge's image.
    Image(Arc<Image<S>>, Part),
    /// The segment that closes a joint.
    Closing(Piece<S>),
}

/// An edge's image over its span, on the sheet that its loop's lift names.
#[derive(Clone, Debug)]
pub(in super::super) struct Image<S: Real> {
    pub(in super::super) pcurve: Pcurve<S>,
    pub(in super::super) span: (S, S),
}

/// Part `i` of `n` equal ones of an image's span, run `forward` or back.
#[derive(Clone, Copy, Debug)]
pub(in super::super) struct Part {
    i: u64,
    n: u64,
    forward: bool,
}

impl Part {
    pub(in super::super) const WHOLE: Self = Self {
        i: 0,
        n: 1,
        forward: true,
    };

    /// The cuts that it runs between, in the span's own order.
    const fn cuts(self) -> [u64; 2] {
        [self.i, self.i + 1]
    }

    /// The cuts as it runs them.
    const fn run(self) -> [u64; 2] {
        let [a, b] = self.cuts();
        if self.forward { [a, b] } else { [b, a] }
    }
}

impl<S: Decide<Value = S>> Image<S> {
    fn cut(&self, i: u64, n: u64) -> S {
        S::station(self.span.0, self.span.1, i, n)
    }

    /// The chart point at the parameter `t`.
    fn at(&self, t: S) -> [S; 2] {
        let p = self.pcurve.eval(t);
        [p.x, p.y]
    }

    fn node(&self, i: u64, n: u64) -> Node<S> {
        let [x, y] = self.at(self.cut(i, n));
        [x, y, S::one()]
    }
}

/// The hull of the brackets of `a` and `b`; `None` where one has no value.
fn held<S: Decide>(a: S, b: S) -> Option<(f64, f64)> {
    let (a, b) = (a.structure_ends()?.pair(), b.structure_ends()?.pair());
    let hull = (a.0.min(b.0), a.1.max(b.1));
    (hull.0.is_finite() && hull.1.is_finite()).then_some(hull)
}

impl<S: Decide<Value = S>> Stretch<S> for Drawn<S> {
    type Drawn = Self;

    /// The parts are counted, and a [`Part`]'s count stays an integer that
    /// an `f64` holds ([`Real::station`]).
    // work-bound: floor — a part cut this often is `2⁻⁵²` of its image, far under the band: a point still not clear of it is not clear of the edge, and is passed over
    const HALVED: usize = 52;

    fn segment(a: Node<S>, b: Node<S>) -> Self {
        Self::Closing(Piece::segment(a, b))
    }

    fn first(&self) -> Node<S> {
        match self {
            Self::Image(image, part) => image.node(part.run()[0], part.n),
            Self::Closing(piece) => piece.first(),
        }
    }

    fn last(&self) -> Node<S> {
        match self {
            Self::Image(image, part) => image.node(part.run()[1], part.n),
            Self::Closing(piece) => piece.last(),
        }
    }

    fn reversed(self) -> Self {
        match self {
            Self::Image(image, part) => {
                let forward = !part.forward;
                Self::Image(image, Part { forward, ..part })
            }
            Self::Closing(piece) => Self::Closing(piece.reversed()),
        }
    }

    /// The image's own box, and its two ends. An end outside the box would be
    /// on one side of a ray here and on the other in the stretch that shares
    /// it, a wrong count that nothing reports. No image was found whose own box
    /// leaves one out (every kind, 350,000 spans at `f64`), but it
    /// states no such promise to the last bit, so the ends are put in here.
    fn bbox(&self) -> Option<Rect> {
        let (image, part) = match self {
            Self::Image(image, part) => (image, part),
            Self::Closing(piece) => return piece.bbox(),
        };
        let [a, b] = part.cuts().map(|i| image.cut(i, part.n));
        let ChartWindow {
            u_min,
            u_max,
            v_min,
            v_max,
        } = image.pcurve.chart_box(a, b);
        let (a, b) = (image.at(a), image.at(b));
        let side = |k: usize, (lo, hi): (S, S)| {
            let (lo, hi) = held(lo, hi)?;
            let ends = held(a[k], b[k])?;
            Some((lo.min(ends.0), hi.max(ends.1)))
        };
        Some(Rect {
            u: side(0, (u_min, u_max))?,
            v: side(1, (v_min, v_max))?,
        })
    }

    fn halves(&self) -> (Self, Self) {
        match self {
            Self::Image(image, part) => {
                let half = |i| {
                    let part = Part {
                        i,
                        n: 2 * part.n,
                        ..*part
                    };
                    Self::Image(Arc::clone(image), part)
                };
                let (a, b) = (half(2 * part.i), half(2 * part.i + 1));
                if part.forward { (a, b) } else { (b, a) }
            }
            Self::Closing(piece) => {
                let (a, b) = piece.halves();
                (Self::Closing(a), Self::Closing(b))
            }
        }
    }

    fn ends(&self) -> ([f64; 2], [f64; 2]) {
        let point = |[x, y, w]: Node<S>| [x / w, y / w].map(middle);
        (point(self.first()), point(self.last()))
    }

    fn straight(&self) -> Option<[Rect; 2]> {
        match self {
            Self::Image(..) => None,
            Self::Closing(piece) => Stretch::straight(piece),
        }
    }

    fn drawn(&self) -> Self {
        self.clone()
    }

    fn at(drawn: &Self, share: f64) -> ([f64; 2], Option<[f64; 2]>) {
        match drawn {
            Self::Image(image, part) => {
                let share = if part.forward { share } else { 1.0 - share };
                #[allow(clippy::cast_precision_loss)] // a part the search draws is a whole image
                let share = (part.i as f64 + share) / part.n as f64;
                let (t0, t1) = (middle(image.span.0), middle(image.span.1));
                let t = super::at_a_searched_point(t0 + (t1 - t0) * share);
                (image.at(t).map(middle), None)
            }
            Self::Closing(piece) => {
                let net = Stretch::drawn(piece);
                <Piece<S> as Stretch<S>>::at(&net, share)
            }
        }
    }
}

/// **An analytic chart**, any of them.
pub(in super::super) struct Revolved<'a, S: Real>(pub(in super::super) &'a Surface<S>);

impl<S: Decide<Value = S>> Chart<S> for Revolved<'_, S> {
    type Stretch = Drawn<S>;

    fn frame(&self, [u, v]: [S; 2]) -> (Point3<S>, Vec3<S>, Vec3<S>) {
        let jet = self.0.jet(u, v);
        (jet.point, jet.du, jet.dv)
    }

    /// Smooth wherever its partials span a plane, which the reader asks
    /// itself.
    fn creased(&self, _: [f64; 2]) -> bool {
        false
    }

    /// The corners of a cube that holds it. From the box's middle a point
    /// is reached along the meridian, whose speed is one number on each of
    /// these charts but a spheroid's, which has a greatest, and
    /// then round the axis, no farther from it than the middle is and the way
    /// along the meridian. Round an elliptic cylinder the speed changes, and is
    /// no more than its greatest radius.
    fn hull(&self, over: Rect) -> Option<Vec<Point3<S>>> {
        let (u, v) = over.centre();
        let half = |(lo, hi): (f64, f64), at: f64| {
            let [lo, hi, at] = [lo, hi, at].map(super::at_a_searched_point::<S>);
            (hi - at).max(at - lo)
        };
        let (hu, hv) = (half(over.u, u), half(over.v, v));
        let (middle, du, _) = self.frame([u, v].map(super::at_a_searched_point));
        let speed = geom_brep::chart_stretch_sup_v(self.0).get();
        let along = speed * hv;
        let round = match self.0 {
            Surface::EllipticCylinder { section, .. } => section.greatest(),
            _ => du.norm() + along,
        };
        let reach = along + round * hu;
        let ways = [-reach, reach];
        let corners = ways.into_iter().flat_map(|x| {
            ways.into_iter()
                .flat_map(move |y| ways.map(|z| middle + Vec3::new(x, y, z)))
        });
        Some(corners.collect())
    }
}

#[cfg(test)]
#[path = "revolved_rows.rs"]
mod revolved_rows;
