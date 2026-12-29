//! What a growth is asked for, at the caller's own scalar.

use geom_core::{Point3, Real, Vec3};

/// What is grown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grown {
    /// A ball, by its radius: a fillet.
    Ball,
    /// A flat, by its setback, the straight distance from the edge to each
    /// foot in the plane square to it: a chamfer.
    Flat,
}

/// **The stretch of the supports' crossing that the edge is.**
#[derive(Clone, Copy, Debug)]
pub struct Stretch<T: Real> {
    /// Where it starts: an open edge's vertex, any point of a closed one.
    pub from: Point3<T>,
    /// The way along it there.
    pub toward: Vec3<T>,
    /// Where it ends, `None` for a closed edge, which goes once round.
    pub to: Option<Point3<T>>,
}
