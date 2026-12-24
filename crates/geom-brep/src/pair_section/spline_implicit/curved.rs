//! **A spline wall against a cylinder, cone, sphere or torus: the hull, the
//! door, the pass and the sweep** (module docs of [`super`]), through the
//! march door, at `f64`.
//!
//! - **The hull.** `φ = f∘S` is the composite of the partner's canonical
//!   form ([`ImplicitForm`]) with the wall's rational chart, so on each Bézier
//!   cell of the wall it is `N/D`: `N` the form written in the wall's
//!   homogeneous channels `(w·x, w·y, w·z, w)` in the partner's frame, a
//!   tensor-product polynomial, and `D` the power of the weight function
//!   of `N`'s degree, whose coefficients are positive. Their Bernstein
//!   coefficients ([`PatchSpans`], formed in certification arithmetic)
//!   bound them over the cell, so `φ` over the cell lies in `hull(N) /
//!   hull(D)`. A net whose every cell's floor in metres is decided of one
//!   sign is apart; one whose largest `|φ|` reads a ceiling in metres
//!   within the zero band lies on the partner
//!   ([`SectionError::CoincidentSurfaces`]); a ceiling in band
//!   escalates. Both metres are read over the net's hull in the
//!   partner's frame, which holds every point of the wall.
//! - **The door.** A side of the rectangle collapsed to a point
//!   ([`crate::chart_singularity::spline_collapsed_row`]) is that point,
//!   the row's control point: `f` there is decided clear of the band, of
//!   one sign, or the pose refuses, naming the side.
//! - **The pass and the sweep**: the wall's boundary pass against the
//!   form ([`ImplicitSection::pass`]) and the regularity sweep
//!   ([`super::sweep`]), as on the plane. A critical point whose value
//!   reads in band, not decided zero, escalates
//!   ([`SectionError::Escalated`]); where the sweep declines otherwise,
//!   the pose is read whole on the same pass, as a plane's is: C3's 1×2
//!   reading over the wall's rectangle ([`ImplicitSection::all`]), every
//!   component listed (`super::listed`), its witness bracketed against
//!   the form. A section left with no component is the certified empty
//!   only where every side of the wall is decided past the band too
//!   (`super::sides`).

use geom::NurbsSurface;
use geom_core::decision::Escalation;
use geom_core::interval::certification::Certification;
use geom_core::interval::{certified_lo, max_bound};
use geom_core::k_stats::{decide, decide_magnitude};
use geom_core::spline::TensorCoeffs;
use geom_core::spline::compose::patch::PatchSpans;
use geom_core::{Band, Bounds, Ends, Interval, Margin, Vec3};

use super::super::{ChartReach, Components, PairSection};
use super::sweep::{self, Declined, Sweep};
use super::{Bracketed, Hull, SplineImplicitPose, contact_reach, door_on, hull_verdict, listed};
use crate::intersect::SectionError;
use crate::ssi::ImplicitSection;
use crate::ssi::residual::{Form, ImplicitForm};

geom_core::decisions! {
    /// How a spline wall's net stands to a curved partner.
    pub enum CurvedPartnerRead {
        /// The net stands off the partner.
        Hull,
        /// The net stands on the partner.
        Coincident,
        /// A pole of the wall stands off the partner.
        Pole,
    }
}

/// **The section read whole** (module docs): C3's 1×2 reading over the
/// wall's rectangle, every component listed.
///
/// # Errors
///
/// The reading's refusal, mapped ([`super::super::whole_reading_refused`]),
/// and [`super::listed`]'s.
pub(super) fn whole(
    pose: &SplineImplicitPose<f64>,
    band: Band,
) -> Result<PairSection<f64>, SectionError> {
    let partner = pose.partner().clone();
    let reading = ImplicitSection::of(&partner, pose.net(), pose.domain(), band)
        .map_err(super::super::whole_reading_refused)?;
    let form = reading.form().clone();
    let out = super::Whole::read(reading, |r| {
        r.all().map_err(super::super::whole_reading_refused)
    })?;
    listed(
        pose.clone(),
        Bracketed {
            surface: &partner,
            form: &form,
        },
        out,
        None,
        band,
    )
}

/// **The pair's classification, the march door's arm for a curved
/// partner** (module docs).
///
/// # Errors
///
/// [`SectionError::DegenerateOperand`] for a partner the form does not
/// read ([`ImplicitForm::of`]) or a net whose composite does not certify; the
/// hull's [`SectionError::CoincidentSurfaces`] and
/// [`SectionError::Escalated`]; the door's
/// [`SectionError::Unaccounted`]; the pass's refusals, mapped
/// ([`super::super::whole_reading_refused`]); the sweep's
/// [`SectionError::Escalated`] at a critical point in band and its
/// [`SectionError::Pinched`] at a node on a cone's apex; where the sweep
/// declines otherwise, the whole reading's ([`whole`]);
/// [`super::sides::none_undecided`]'s; and, where the section would have no
/// component, [`super::sides::past_the_band`]'s and
/// [`super::never_empty_in_band`]'s.
pub(super) fn section(
    pose: SplineImplicitPose<f64>,
    band: Band,
) -> Result<PairSection<f64>, SectionError> {
    let form = ImplicitForm::of(pose.partner())
        .map_err(|what| SectionError::DegenerateOperand { what })?;
    if hull(&form, pose.net(), band)? == Hull::Apart {
        return Ok(pose.section(Components::Counted(Vec::new())));
    }
    door(&form, pose.net(), band)?;
    let domain = pose.domain();
    let partner = pose.partner().clone();
    let reading = ImplicitSection::of(&partner, pose.net(), domain, band)
        .map_err(super::super::whole_reading_refused)?;
    let reach = {
        let pass = reading
            .pass()
            .map_err(super::super::whole_reading_refused)?;
        super::sides::none_undecided(&pass, reading.boxes(), &form, band)?;
        pass.crossings
            .iter()
            .map(|c| ChartReach::side(c.at.side))
            .chain(pass.contacts.iter().map(contact_reach))
            .fold(ChartReach::default(), ChartReach::or)
    };
    match sweep::sweep(
        reading.boxes(),
        &form,
        reading.account_floor(),
        band,
        pose.ball().certified_diameter(),
    ) {
        Sweep::Declined(Declined::InBand(_, why)) => Err(SectionError::Escalated(why)),
        Sweep::Declined(Declined::Apex) => Err(SectionError::Pinched {
            predicate: crate::ssi::residual::SingularPointRead::AtApex.erased(),
        }),
        Sweep::Declined(declined) => {
            let out = super::Whole::read(reading, |r| {
                r.all().map_err(super::super::whole_reading_refused)
            })?;
            super::never_empty_in_band(&out, declined, (pose.net(), &form), band)?;
            let partner = Bracketed {
                surface: &partner,
                form: &form,
            };
            listed(pose, partner, out, None, band)
        }
        Sweep::Enclosing { decided } => {
            let (out, listing) = super::read_listing(reading, &decided)?;
            let partner = Bracketed {
                surface: &partner,
                form: &form,
            };
            listed(pose, partner, out, Some(&listing.of(&decided)), band)
        }
        Sweep::LoopFree(decided) if super::crosses(&decided, reach) => {
            let (out, listing) = super::read_listing(reading, &decided)?;
            let partner = Bracketed {
                surface: &partner,
                form: &form,
            };
            listed(pose, partner, out, Some(&listing.of(&decided)), band)
        }
        Sweep::LoopFree(decided) => {
            if decided.is_empty() && !reach.any() {
                super::sides::past_the_band(reading.boxes(), &form, band)?;
            }
            let witnesses = super::witnesses(reading.boxes(), &decided);
            drop(reading);
            Ok(super::loop_free(pose, reach, &decided, &witnesses))
        }
    }
}

/// The net's control points in the partner's frame, each certified, and
/// their hull, which holds every point of the wall.
fn framed(
    form: &ImplicitForm,
    net: &NurbsSurface<f64>,
) -> Result<(Vec<Vec3<Interval>>, Vec3<Interval>), SectionError> {
    let framed: Vec<Vec3<Interval>> = net
        .control()
        .iter()
        .map(|&p| form.framed_point(p))
        .collect();
    let certified =
        |v: &Vec3<Interval>| v.x.is_certified() && v.y.is_certified() && v.z.is_certified();
    let Some(&first) = framed.first() else {
        return Err(SectionError::DegenerateOperand {
            what: "the spline wall's net has no control point",
        });
    };
    if !framed.iter().all(certified) {
        return Err(SectionError::DegenerateOperand {
            what: "a control point of the spline wall does not certify in the partner's frame",
        });
    }
    let hull = framed.iter().skip(1).fold(first, |h, v| {
        Vec3::new(
            Interval::hull(h.x, v.x),
            Interval::hull(h.y, v.y),
            Interval::hull(h.z, v.z),
        )
    });
    Ok((framed, hull))
}

/// **Stage 1, the hull** (module docs).
///
/// # Errors
///
/// [`SectionError::DegenerateOperand`] where the composite does not
/// certify; [`SectionError::CoincidentSurfaces`] for a net within the
/// zero band of the partner everywhere (D10); [`SectionError::Escalated`]
/// where its ceiling is in the band.
pub(super) fn hull(
    form: &ImplicitForm,
    net: &NurbsSurface<f64>,
    band: Band,
) -> Result<Hull, SectionError> {
    let (framed, box_) = framed(form, net)?;
    let (ku, kv) = (net.knots_u_f64_interim(), net.knots_v_f64_interim());
    let nv = kv.control_count();
    let weights = net.weights();
    let coord = |v: &Vec3<Interval>, c: usize| match c {
        0 => v.x,
        1 => v.y,
        _ => v.z,
    };
    let channel = |c: usize| {
        PatchSpans::decompose(
            &TensorCoeffs::from_fn(ku, kv, |i, j| {
                let k = i * nv + j;
                Interval::point(weights[k]) * coord(&framed[k], c)
            }),
            &[],
            &[],
        )
    };
    let (gx, gy, gz) = (channel(0), channel(1), channel(2));
    let gw = PatchSpans::decompose(
        &TensorCoeffs::from_fn(ku, kv, |i, j| Interval::point(weights[i * nv + j])),
        &[],
        &[],
    );
    let w2 = gw.mul(&gw);
    let radial = gx.mul(&gx).add(&gy.mul(&gy));
    let (num, den) = match form.form() {
        Form::Plane => (gz, gw),
        Form::Cylinder { radius } => (radial.sub(&w2.scale(radius.sqr())), w2),
        Form::Cone { sin, cos } => (
            radial.scale(cos.sqr()).sub(&gz.mul(&gz).scale(sin.sqr())),
            w2,
        ),
        Form::Sphere { radius } => (radial.add(&gz.mul(&gz)).sub(&w2.scale(radius.sqr())), w2),
        // As the patch composite associates it
        // (`geom_core::spline::compose::patch::canonical_patch_composite`):
        // `A² + 4R²·W²·(Z² − r²W²)`, `A = |G|² − (R² + r²)·W²`, the same
        // polynomial with no term of size `R⁴`.
        Form::Torus { major, minor } => {
            let z2 = gz.mul(&gz);
            let a = radial.add(&z2).sub(&w2.scale(major.sqr() + minor.sqr()));
            let tube = z2.sub(&w2.scale(minor.sqr()));
            let four = Interval::point(4.0) * major.sqr();
            (a.mul(&a).add(&w2.mul(&tube).scale(four)), w2.mul(&w2))
        }
    };
    let (nu, nvc) = num.cell_counts();
    let mut values = Vec::with_capacity(nu * nvc);
    for su in 0..nu {
        for sv in 0..nvc {
            let d = den.cell_hull(su, sv);
            let f = num.cell_hull(su, sv) / d;
            if !(certified_lo(d) > 0.0 && f.is_certified()) {
                return Err(SectionError::DegenerateOperand {
                    what: "the composite of the partner's form and the spline wall does not \
                           certify over a cell of the wall",
                });
            }
            values.push(f);
        }
    }
    let sides: Vec<_> = values
        .iter()
        .map(|&f| {
            decide(
                CurvedPartnerRead::Hull,
                Margin::of(form.floor_metres(f, box_)),
                band,
            )
            .ok()
        })
        .collect();
    hull_verdict(&sides, || {
        let reach = values.iter().fold(0.0, |m, f| {
            max_bound(m, f.ends().map_or(f64::NAN, Ends::mag))
        });
        let ceiling = form.ceiling_metres(reach, box_);
        decide_magnitude(CurvedPartnerRead::Coincident, Margin::of(ceiling), band)
            .map_err(Escalation::erased)
    })
}

/// **The door's collapsed sides** (module docs).
///
/// # Errors
///
/// [`SectionError::Unaccounted`], naming the side.
pub(super) fn door(
    form: &ImplicitForm,
    net: &NurbsSurface<f64>,
    band: Band,
) -> Result<(), SectionError> {
    door_on(net, form.name(), |p| {
        let q = form.framed_point(p);
        decide(
            CurvedPartnerRead::Pole,
            Margin::of(form.floor_metres(form.value(q), q)),
            band,
        )
        .ok()
    })
}

/// The regularity sweep of the pair `a`, `b` at `band`, read as
/// [`section`] reads it.
#[cfg(test)]
#[allow(clippy::expect_used)]
fn swept(a: &geom::Surface<f64>, b: &geom::Surface<f64>, band: Band) -> Sweep {
    let pose = SplineImplicitPose::of(a, b).expect("a curved partner and a spline");
    let form = ImplicitForm::of(pose.partner()).expect("the partner's form");
    let partner = pose.partner().clone();
    let reading =
        ImplicitSection::of(&partner, pose.net(), pose.domain(), band).expect("the pair is read");
    sweep::sweep(
        reading.boxes(),
        &form,
        reading.account_floor(),
        band,
        pose.ball().certified_diameter(),
    )
}

#[cfg(test)]
mod cone_rows;
#[cfg(test)]
mod rows;
