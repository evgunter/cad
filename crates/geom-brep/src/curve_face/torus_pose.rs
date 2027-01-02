//! **A line against a torus, as the rows of its crossings draw one**: the pose,
//! the boxes about it and their members.

use geom::Line;
use geom_core::{Band, Interval, Point3, Tol, UnitVec3, Vec3};

/// A line against a torus: its centre and axis, and its radii.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pose {
    pub(super) line: Line<f64>,
    pub(super) torus: Line<f64>,
    pub(super) radii: (f64, f64),
}

pub(super) fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness band")
}

impl Pose {
    /// Every number of the pose within `wide` of what is stored, and each
    /// direction the unit along such numbers.
    pub(super) fn boxed(
        &self,
        wide: f64,
    ) -> (Line<Interval>, Line<Interval>, (Interval, Interval)) {
        let x = |x: f64| Interval::from_bounds(x - wide, x + wide);
        let line = |l: Line<f64>| Line {
            origin: l.origin.map(x),
            dir: UnitVec3::along(l.dir.get().map(x)),
        };
        (
            line(self.line),
            line(self.torus),
            (x(self.radii.0), x(self.radii.1)),
        )
    }

    /// A member of [`Self::boxed`]: each number moved by `part` of `wide`.
    pub(super) fn near(mut self, wide: f64, mut part: impl FnMut() -> f64) -> Self {
        let mut near = |x: f64| x + wide * part();
        for l in [&mut self.line, &mut self.torus] {
            let (o, d) = (l.origin, l.dir.get());
            l.origin = Point3::new(near(o.x), near(o.y), near(o.z));
            l.dir = UnitVec3::along(Vec3::new(near(d.x), near(d.y), near(d.z)));
        }
        self.radii = (near(self.radii.0), near(self.radii.1));
        self
    }
}
