//! **A cylinder and a ring torus tangent along a meridian of one radius**
//! (C5, C7): the cylinder's axis touches the torus's core circle and the
//! two radii are one, so the tube's circle in the plane of touch lies on
//! both.
//!
//! # The class
//!
//! Every such pair, at any scale and in either place of the torus: the
//! pose is read from the two surfaces alone
//! ([`SharedMeridian::read`]), so it is one class whether the tube bends
//! toward a body on the cylinder or away from it. The two surfaces are
//! whole, and hold both.
//!
//! # The section, in closed form
//!
//! Let `C` be the point where the axis touches the core, `x` the distance
//! from `C` toward the torus's centre, `y` along the torus's axis and `w`
//! along the cylinder's; `R` and `r` the torus's radii. The torus is the
//! zero of `F = (x'² + w² + y² + R² − r²)² − 4R²(x'² + w²)`, `x' = R − x`.
//! On the cylinder, `x² + y² = r²`, this is
//!
//! ```text
//! F = (2R² − 2Rx + w²)² − 4R²(R² − 2Rx + x² + w²) = w²·(w² − 4Rx).
//! ```
//!
//! So the section is two loops of the cylinder, and no more:
//!
//! - **the meridian** `w = 0`, a double root: `F` does not change sign
//!   across it, so the surfaces touch along it and do not cross;
//! - **the branch** `w² = 4Rx`, a simple root off `w = 0`: they cross
//!   along it. It holds `x ≥ 0` alone, the half of the wall toward the
//!   torus's centre.
//!
//! On the cylinder `w² − 4Rx = (x − 2R)² + y² + w² − (4R² + r²)`, so the
//! branch is the cylinder's section by **the cofactor**: the sphere about
//! `C + 2R·x̂` (the core's point opposite `C`) of radius `√(4R² + r²)`
//! ([`SharedMeridian::cofactor`]). That pair is a cylinder × sphere in one
//! loop, transverse everywhere: the walls' normals at a point of the
//! branch have
//!
//! ```text
//! cos θ = (r² − 2Rx) / (r·√(4R² + r²)),
//! ```
//!
//! affine in `x` over `[0, r]`, so `sin θ` is least at an end: `2R` or
//! `2√(Rr)`, over `√(4R² + r²)`. So the branch is marched, fitted and
//! certified as that pair's section, and it runs through the nodes below
//! as through any other of its points.
//!
//! # The nodes
//!
//! The two loops meet where `w = 0` and `x = 0`: the two points
//! `C ± r·ŷ`, **the neutral points**, where `κ_rel` is zero (C7). There
//! `F = w²(w² − 4Rx)` has no second-order part: its Hessian vanishes, so
//! the point is no crossing of the kind the relative second fundamental
//! form reads (C5's), and no reader of that form is asked about it. What
//! certifies it is the factoring:
//!
//! - the section near it is the zero of a product, and each factor's own
//!   zero is a smooth arc of the wall: `w = 0`, and `w² = 4Rx`, whose
//!   gradient there is `−4R·x̂`;
//! - the two arcs leave it square to each other, the meridian along `x̂`
//!   and the branch along `ŵ`, so four rays leave it and no others;
//! - `F`'s sign is `w² − 4Rx`'s, so which surface is outside changes across
//!   the branch and not across the meridian. The torus lies outside the
//!   cylinder where `x > w²/4R` ([`NodeSides::Across`]).
//!
//! **`κ_rel`'s zero is simple.** Along the meridian the torus's normal
//! curvature across it is `cos φ/(R − r·cos φ)`, `x = r·cos φ`, and the
//! cylinder's is zero, so `κ_rel` vanishes at `cos φ = 0` alone, and its
//! rate in `φ` there is `∓1/R`. A ring torus is decided to have `R > r > 0`
//! where it is made, so no pose of the class has a multiple zero, and
//! there is none to refuse.
//!
//! # What is decided, and where
//!
//! The class is a coincidence decided once, here, on two margins in
//! metres: the axis's distance from the core's point in the plane of
//! touch, and the difference of the radii
//! ([`TorusArmRead::SharedMeridianPlace`],
//! [`TorusArmRead::SharedMeridianRadius`]), past the square tilt the
//! stance read. A pair decided off it keeps the tangent or the transverse
//! reading that it has without this class. So does a pair whose margin the
//! band does not decide: it is a tangency already decided, listed as one
//! component that no operation cuts along, and it is refused as that.
//! Inside the band the stored surfaces are not exactly tangent, and the
//! curves above are the class's, within the band of both: so the fitted
//! branch is bounded against the torus itself, and not only against the
//! cofactor, both where it is carried and at rest
//! (`edge_nurbs::analytic_rung3`).

use geom::{Curve3, Surface};
use geom_core::k_stats::decide_reported;
use geom_core::{Band, Decide, Indeterminate, Margin, MarginDiag, Point3, Real, Sign, Vec3};

use super::torus::Ring;
use super::torus_arms::{SquareWall, TorusArmRead, square_pose};
use super::{
    CarryError, CarryRefusal, ClassCarrier, ComponentEnds, ComponentShape, NodeEnd, NodeEnds,
    NodeLine, NodeSides, PairSide, RaySense, SectionComponent, SectionNode, SectionRead,
    SiteReading, SsiLane, pair_section,
};
use crate::locus_certificate::{LocusCertificate, fitted_span, net_over};
use crate::ssi::SsiError;
use crate::ssi::certify::{IncidenceOperand, Lane, Refused, incidence_limbs};

/// **The shared meridian of a cylinder and a ring torus, decided**
/// (module docs).
#[derive(Clone, Copy, Debug)]
pub struct SharedMeridian<T: Real> {
    /// The point where the cylinder's axis touches the core circle, on
    /// the core.
    touch: Point3<T>,
    /// The torus's unit axis `ŷ`: the nodes stand `±r` along it.
    up: Vec3<T>,
    /// The cylinder's unit axis `ŵ`.
    along: Vec3<T>,
    /// The unit direction `x̂` from the touch toward the torus's centre.
    toward: Vec3<T>,
    /// Whether `(x̂, ŵ, ŷ)` is right-handed.
    right_handed: bool,
    /// The torus's own frame and radii.
    frame: geom::Frame<T>,
    big_r: T,
    tube: geom_core::Size<T>,
    /// The two margins that decided it, jointly.
    margin: MarginDiag,
}

impl<T: Decide> SharedMeridian<T> {
    /// **The shared meridian of `cylinder` and `torus`**, `None` where the
    /// pair is decided to have none: the one decision of the class, which
    /// the section value makes of its pose and the certificate at rest
    /// makes again of the stored pair.
    ///
    /// # Errors
    ///
    /// The margin the band does not decide.
    pub(crate) fn of(
        cylinder: &Surface<T>,
        torus: &Surface<T>,
        band: Band,
    ) -> Result<Option<Self>, Indeterminate> {
        let &Surface::Cylinder { radius, .. } = cylinder else {
            return Ok(None);
        };
        let (Some(axis), Some(ring)) = (cylinder.axis_line(), Ring::of(torus)) else {
            return Ok(None);
        };
        match square_pose(ring, axis, band) {
            Some(wall) => Self::read(ring, &wall, radius.get(), band),
            None => Ok(None),
        }
    }

    /// [`Self::of`] on a pose whose wall is read square to the torus's
    /// axis.
    pub(super) fn read(
        ring: Ring<T>,
        wall: &SquareWall<T>,
        radius: T,
        band: Band,
    ) -> Result<Option<Self>, Indeterminate> {
        let [big_r, r] = ring.radii();
        let (e, z0) = wall.trace();
        let off = Margin::of(((e.abs() - big_r).powi(2) + z0.powi(2)).sqrt());
        let place = decide_reported(TorusArmRead::SharedMeridianPlace, off, band)
            .map_err(|e| e.erased())?;
        if place.sign != Sign::Zero {
            return Ok(None);
        }
        let of_radii = Margin::of(radius - r);
        let radii = decide_reported(TorusArmRead::SharedMeridianRadius, of_radii, band)
            .map_err(|e| e.erased())?;
        if radii.sign != Sign::Zero {
            return Ok(None);
        }
        let (along, across) = wall.directions();
        // The place is decided at the core, `R` off the torus's axis, so
        // the trace's side is the value's own sign.
        let plus = matches!(
            geom_core::k_stats::decide(TorusArmRead::SharedMeridianSide, Margin::of(e), band)
                .map_err(|e| e.erased())?,
            Sign::Positive
        );
        let out = if plus { across } else { -across };
        Ok(Some(Self {
            touch: ring.center() + out * big_r,
            up: ring.axis(),
            along,
            toward: -out,
            // `across = ŷ × ŵ`, so `(−across) × ŵ = ŷ`.
            right_handed: plus,
            frame: ring.frame(),
            big_r,
            tube: ring.tube_size(),
            margin: place.margin.jointly(radii.margin),
        }))
    }

    /// **The cofactor** (module docs): the sphere that cuts the cylinder in
    /// the branch.
    ///
    /// # Errors
    ///
    /// The radius's mint's, `√(4R² + r²)` past what the scalar holds.
    pub fn cofactor(&self, band: Band) -> Result<Surface<T>, geom::NotARadius> {
        let two_r = self.big_r + self.big_r;
        let radius = (two_r.powi(2) + self.tube.get().powi(2)).sqrt();
        Ok(Surface::Sphere {
            frame: self.frame.with_origin(self.touch + self.toward * two_r),
            radius: geom::Radius::new(radius, band)?,
        })
    }
}

impl<T: Real> SharedMeridian<T> {
    /// The margins that decided the class, jointly.
    #[must_use]
    pub fn margin(&self) -> MarginDiag {
        self.margin
    }

    /// The meridian, from the first neutral point.
    #[must_use]
    pub fn meridian(&self) -> Curve3<T> {
        Curve3::Circle(geom::Circle::new(
            #[expect(
                clippy::disallowed_methods,
                reason = "the meridian's own frame, of two unit directions square to each other"
            )]
            geom::Frame::new(self.touch, self.along, self.up),
            self.tube,
        ))
    }

    /// **The two neutral points as the value lists them** (module docs):
    /// at `C + r·ŷ`, then `C − r·ŷ`. `torus` is the torus's place in the
    /// pair.
    #[must_use]
    pub(super) fn nodes(&self, torus: PairSide) -> [SectionNode<T>; 2] {
        [true, false].map(|first| {
            let normal = if first { self.up } else { -self.up };
            SectionNode {
                point: self.touch + normal * self.tube.get(),
                normal,
                lines: [
                    self.toward,
                    if self.right_handed == first {
                        self.along
                    } else {
                        -self.along
                    },
                ],
                sides: NodeSides::Across(torus),
            }
        })
    }

    /// The end at `node` of the branch's arc on the side of the meridian
    /// that the cylinder's axis points to (`forward`) or the other.
    fn branch_end(&self, node: usize, forward: bool) -> NodeEnd {
        let along = (forward == (node == 0)) == self.right_handed;
        NodeEnd {
            node,
            line: NodeLine::Second,
            sense: if along {
                RaySense::Along
            } else {
                RaySense::Against
            },
        }
    }

    /// **The four arcs between the nodes**: the meridian's two halves, the
    /// one toward the torus's centre first, then the branch's two, the one
    /// along the cylinder's axis first. An arc claims no winding: the
    /// joined set winds about both walls, as the meridian does.
    #[must_use]
    pub(super) fn arcs(&self) -> Vec<SectionComponent<T>> {
        let r = self.tube.get();
        let turn = T::pi();
        let end = |node, line, sense| Some(NodeEnd { node, line, sense });
        let open = |start, end| ComponentShape::Open {
            ends: ComponentEnds {
                nodes: NodeEnds { start, end },
                ..ComponentEnds::default()
            },
        };
        let meridian = self.meridian();
        // The meridian leaves the first node along `ŵ × ŷ`, which is `x̂`
        // where `(x̂, ŵ, ŷ)` is right-handed.
        let side = self.toward * r;
        let half = |k: i32| {
            let sense = if (k == 0) == self.right_handed {
                RaySense::Along
            } else {
                RaySense::Against
            };
            let ends = [
                end(0, NodeLine::First, sense),
                end(1, NodeLine::First, sense),
            ];
            let span = (turn * T::integer(k), turn * T::integer(k + 1));
            SectionComponent::closed_form(
                if k == 0 {
                    open(ends[0], ends[1])
                } else {
                    open(ends[1], ends[0])
                },
                [false, false],
                Some(
                    self.touch
                        + if (k == 0) == self.right_handed {
                            side
                        } else {
                            -side
                        },
                ),
                ClassCarrier::Touching {
                    curve: meridian.clone(),
                    span,
                },
            )
        };
        // Farthest along the wall, the branch stands over the ruling
        // nearest the torus's centre, `x = r`.
        let reach = {
            let rr = self.big_r * r;
            (rr + rr + rr + rr).sqrt()
        };
        let branch = |forward: bool| {
            let w = if forward { reach } else { -reach };
            SectionComponent::closed_form(
                open(
                    Some(self.branch_end(0, forward)),
                    Some(self.branch_end(1, forward)),
                ),
                [false, false],
                Some(self.touch + self.toward * r + self.along * w),
                ClassCarrier::General,
            )
        };
        let (near, far) = if self.right_handed { (0, 1) } else { (1, 0) };
        vec![half(near), half(far), branch(true), branch(false)]
    }
}

/// One arc of the branch, as [`SharedMeridian::march`] carries it.
pub(super) struct BranchArc {
    /// The arc's own carrier over its whole domain, certified between the
    /// cylinder and the cofactor.
    pub(super) locus: LocusCertificate<f64>,
    /// The nodes it leaves and reaches.
    pub(super) nodes: NodeEnds,
}

impl SharedMeridian<f64> {
    /// **The branch's two arcs, carried** (module docs): the one loop the
    /// cylinder and the `cofactor` meet in, marched as that pair's section
    /// is, and cut at its feet of the two `nodes`. Each arc is certified by
    /// itself between those two surfaces, node to node, and bounded
    /// against the torus.
    ///
    /// # Errors
    ///
    /// The cofactor pair's section's and its march's; a desync where the
    /// pair does not meet in one loop through the two nodes.
    pub(super) fn march(
        &self,
        (cylinder, torus): (&Surface<f64>, &Surface<f64>),
        cofactor: &Surface<f64>,
        nodes: &[SectionNode<f64>],
        band: Band,
    ) -> Result<Vec<BranchArc>, CarryError> {
        let not_one_loop =
            CarryError::Desync("a shared meridian's branch is not one loop of its cofactor pair");
        let pair = pair_section(cylinder, cofactor, None, None::<geom_core::NoLane>, band);
        let Ok(SectionRead::Built(section)) = pair else {
            return Err(not_one_loop);
        };
        let (searched, extent) = crate::ssi::searched_over(section.pose().domain());
        let carried = section.carry(Some(SsiLane::marched()), band)?;
        let ([branch], &[first, second]) = (carried.components(), nodes) else {
            return Err(not_one_loop);
        };
        let Some(turn) = branch.carrier().curve().period() else {
            return Err(not_one_loop);
        };
        let foot = |node: SectionNode<f64>| match carried.site(node.point, band)? {
            SiteReading::OnArc(foot) => Ok(foot.t),
            SiteReading::AtNode(_) | SiteReading::AtJoint(_) => Err(CarryError::Desync(
                "a cylinder and its cofactor list a node, and cross at every point they share",
            )),
        };
        let feet = [foot(first)?, foot(second)?];
        [(0, 1), (1, 0)]
            .into_iter()
            .map(|(from, to)| {
                let (t0, t1) = (feet[from], feet[to]);
                let span = (t0, if t1 > t0 { t1 } else { t1 + turn.length() });
                let net = Curve3::Nurbs(net_over(branch.carrier().curve(), span));
                let span_of = fitted_span(&net);
                let forward = {
                    let mid = net.mid_point(span_of.0, span_of.1);
                    (mid - self.touch).dot(self.along) > 0.0
                };
                let refused = |e: SsiError| CarryError::Refused(CarryRefusal::March(e));
                incidence_limbs(
                    &net,
                    span_of,
                    &[IncidenceOperand::Analytic(torus)],
                    band,
                    &mut Refused::default(),
                )
                .map_err(refused)?;
                let lane = Lane::Spatial {
                    pair: (cylinder, cofactor),
                    searched,
                };
                let locus = LocusCertificate::searched(net, lane, extent, band)
                    .map_err(|located| refused(located.error))?;
                Ok(BranchArc {
                    locus,
                    nodes: NodeEnds {
                        start: Some(self.branch_end(from, forward)),
                        end: Some(self.branch_end(to, forward)),
                    },
                })
            })
            .collect()
    }
}
