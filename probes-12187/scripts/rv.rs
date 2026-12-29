/// REVIEW PROBE (12187): flat data in, the gate's own answers out.
#[allow(missing_docs, clippy::all, clippy::disallowed_methods)]
pub mod rv {
    use super::*;
    use geom_core::{Point3, Vec3};

    #[derive(Clone, Debug)]
    pub enum PCurve {
        Line,
        Carrier(geom::Curve3<f64>, (f64, f64), bool),
    }
    #[derive(Clone, Debug)]
    pub struct PEdge {
        pub edge: u64,
        pub start: (u64, Point3<f64>),
        pub end: (u64, Point3<f64>),
        pub curve: PCurve,
    }
    fn vk(n: u64) -> VertexKey {
        slotmap::KeyData::from_ffi((1u64 << 32) | n).into()
    }
    fn ek(n: u64) -> EdgeKey {
        slotmap::KeyData::from_ffi((1u64 << 32) | n).into()
    }
    pub fn wall(origin: Point3<f64>, normal: Vec3<f64>, es: &[PEdge]) -> MovedWall<f64> {
        let mut pts: Vec<Point3<f64>> = Vec::new();
        let mut vertices = Vec::new();
        let edges = es
            .iter()
            .map(|e| {
                pts.push(e.start.1);
                if !vertices.contains(&vk(e.start.0)) {
                    vertices.push(vk(e.start.0));
                }
                let curve = match &e.curve {
                    PCurve::Line => EdgeArc::Line,
                    PCurve::Carrier(c, (t0, t1), plus) => {
                        for i in 0..=64 {
                            pts.push(c.eval(t0 + (t1 - t0) * f64::from(i) / 64.0));
                        }
                        let (v0, v1) = if *plus {
                            (vk(e.start.0), vk(e.end.0))
                        } else {
                            (vk(e.end.0), vk(e.start.0))
                        };
                        match c {
                            geom::Curve3::Circle(_) | geom::Curve3::Ellipse(_) => EdgeArc::Conic {
                                carrier: c.clone(),
                                from: (*t0, v0),
                                to: (*t1, v1),
                            },
                            _ => EdgeArc::Arc(ArcPiece::along(
                                c,
                                geom::carrier_speed::speed_sup(c),
                                None,
                                (*t0, *t1),
                                *plus,
                            )),
                        }
                    }
                };
                BoundaryEdge {
                    edge: ek(e.edge),
                    start: (vk(e.start.0), e.start.1),
                    end: (vk(e.end.0), e.end.1),
                    curve,
                }
            })
            .collect();
        let f = |g: fn(f64, f64) -> f64| {
            pts.iter().skip(1).fold(pts[0], |a, p| {
                Point3::new(g(a.x, p.x), g(a.y, p.y), g(a.z, p.z))
            })
        };
        MovedWall {
            face: FaceKey::default(),
            solid: SolidKey::default(),
            origin,
            normal,
            edges,
            vertices,
            lo: f(f64::min),
            hi: f(f64::max),
        }
    }
    /// The gate's answer: `Ok(None)` clear, `Ok(Some)` crosses, `Err` in band.
    pub fn pair(a: &MovedWall<f64>, b: &MovedWall<f64>, band: Band) -> Result<Option<f64>, String> {
        walls_cross(a, b, band).map_err(|e| format!("{e:?}"))
    }
    /// The wall's cut by the line through `o` along `d`.
    pub fn cut(
        a: &MovedWall<f64>,
        o: Point3<f64>,
        d: Vec3<f64>,
        band: Band,
    ) -> Result<Vec<(f64, f64)>, String> {
        a.cut(
            geom::Line {
                origin: o,
                dir: UnitVec3::along(d),
            },
            band,
        )
        .map_err(|e| format!("{e:?}"))
    }
}
