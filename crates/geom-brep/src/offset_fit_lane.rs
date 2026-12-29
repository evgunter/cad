//! **The offset fit, as an injected door** — the one derivation in the
//! certification machinery that is written at a single scalar.
//!
//! [`crate::offset_fit`] derives an offset surface's fit and its
//! two-limb certificate at `f64`. Everything that consumes such a
//! surface is scalar-generic: a slot's certifying door (`topo`'s
//! `SurfaceSlot::certify`) takes its certifier as an argument, so an
//! `ApproxSurface<T>` is representable at every scalar and a body
//! carrying one reaches the
//! validator, the offset mint and the transform door at whatever
//! scalar its owner holds. So the absence here is **not** a
//! certification right and cannot be spelled as a bound: it is the
//! absence of a DERIVATION, and the passes carry it as an [`Option`].
//!
//! [`OffsetFitLane`] is that door: its operations in one value,
//! with one constructor ([`OffsetFitLane::fit`]) which exists at `f64`
//! alone. Holding one IS the statement that the fit is derivable at
//! the scalar it is parameterised by, and a pass holding `None`
//! refuses typed.
//!
//! **Where the `Some` comes from.** One seam answers it —
//! `topo::AtRestPolicy::offset_fit_lane`, DL3's per-scalar policy home
//! (`docs/DUAL-DESIGN.md`) — and five sites read that seam: check 1's
//! tier-3 battery, the two certified validation doors it serves, the
//! offset mint (`topo::replace_face`) and the transform's surface map
//! (`topo::transform`). `f64` answers `Some`, every other scalar
//! answers `None`, and `None` means *"the fit is derived at `f64`
//! only"* — never *"a value of this scalar may not certify"*, which is
//! the missing [`geom_core::CertifiedEnclosure`] impl (DL1) and a
//! different fact about a different thing.
//!
//! The shape is the one the fitted-pcurve door and the plane × NURBS
//! lane share ([`crate::FittedLane`], [`crate::NurbsLane`]), for the
//! same reason and with the same discipline: a caller that can
//! derive hands the door in, a caller that cannot hands `None` and gets
//! the typed refusal its pass already had. Under H5's ratified ruling 3
//! (PR 2701) the door is the parameter a mixed pass takes;
//! the scalar seam that produces it is the per-scalar policy that cut
//! leaves standing, folded into `topo::AtRestPolicy` rather than
//! carried on a trait of its own.
//!
//! # This file is on the shell's offset chain
//!
//! All three doors take the run's ε as the [`Tol`] witness and no
//! `f64` epsilon — nor a band beside it: the band the fit's meters
//! read is derived from the same witness, inside the door — and the
//! SHELL-TOLERANCE-CHAIN census
//! (`crates/topo/tests/shell_tolerance_chain.rs`) carries this file
//! with none declared: an `f64` tolerance parameter or an `.eps()`
//! read here reds that census and has to be said what it is for.

use geom::surfaces::NurbsSurface;
use geom_core::{Point3, Real, Tol, Vec3, WorkAllowance, WorkNeed};

use crate::OffsetFitError;
use crate::blend_fit::{BlendFitError, SpineStretch};

/// **The offset-fit door**: the offset-fit operations the
/// certification passes reach, in one value — over two bodies, because
/// [`OffsetFitLane::recertify`] and [`OffsetFitLane::remap`] are one
/// certifier reached from a surface and from an unpacked triple.
///
/// Its one constructor is [`OffsetFitLane::fit`], at `f64`, so holding
/// a value of this type IS the statement that the fit is derivable at
/// the scalar it is parameterised by. There is no other way to make one
/// and there is no third outcome: a pass holding `None` refuses typed.
#[derive(Clone, Copy)]
#[allow(clippy::type_complexity)]
pub struct OffsetFitLane<T: geom_core::Certifies> {
    /// [`OffsetFitLane::fit_spec`]'s body.
    fitting: fn(
        std::sync::Arc<NurbsSurface<T>>,
        T,
        Tol,
        WorkAllowance,
    ) -> Result<(geom::SurfaceSpec<T>, WorkNeed), OffsetFitError>,
    /// [`OffsetFitLane::fit_blend_spec`]'s body.
    fitting_blend: fn(
        std::sync::Arc<geom::BlendDescription<T>>,
        SpineStretch<T>,
        Tol,
    ) -> Result<geom::SurfaceSpec<T>, BlendFitError>,
    /// [`OffsetFitLane::blend_across`]'s body.
    across: fn(
        geom::BlendForm,
        [geom::BlendSupport<T>; 2],
        T,
        Point3<f64>,
        (Point3<T>, Vec3<T>),
    ) -> Result<geom::BlendDescription<T>, BlendFitError>,
    /// [`OffsetFitLane::minted`]'s body: the certifier on a fresh fit.
    minted: fn(
        &geom::SurfaceDescription<T>,
        &NurbsSurface<T>,
        geom::ApproxWindow,
        Tol,
    ) -> Result<geom::FitCertificate, OffsetFitError>,
    /// The certifier over a `(description, fit, window)` triple:
    /// [`OffsetFitLane::remap`]'s body, and [`OffsetFitLane::recertify`]'s
    /// on a surface's own triple.
    certify: fn(
        &geom::SurfaceDescription<T>,
        &NurbsSurface<T>,
        geom::ApproxWindow,
        Tol,
    ) -> Result<geom::FitCertificate, OffsetFitError>,
}

/// The scalars that hold an [`OffsetFitLane`], by their
/// [`Real::NAME`]s — the replay list the offset-fit refusals render.
/// Membership is the policy's answer, which this crate cannot read, so
/// topo pins it against `AtRestPolicy::offset_fit_lane` at every scalar
/// (`lane0_r2_probes.rs`).
pub const OFFSET_FIT_DOOR_HOLDERS: &[&str] = &[<f64 as Real>::NAME];

/// A list of scalar names rendered as one noun phrase — `the f64
/// scalar`, `the f64, interval or symbolic scalar` — for a refusal
/// that says where a door is held.
#[derive(Clone, Copy, Debug)]
pub struct ScalarList(pub &'static [&'static str]);

impl core::fmt::Display for ScalarList {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("the ")?;
        let n = self.0.len();
        for (i, name) in self.0.iter().enumerate() {
            let sep = match (i, n - i) {
                (0, _) => "",
                (_, 1) => " or ",
                _ => ", ",
            };
            write!(f, "{sep}{name}")?;
        }
        f.write_str(" scalar")
    }
}

impl OffsetFitLane<f64> {
    /// The `f64` fit — the whole inventory of this door, and the only
    /// constructor there is.
    #[must_use]
    pub const fn fit() -> Self {
        Self {
            fitting: crate::offset_fit::fit_offset_spec,
            fitting_blend: crate::blend_fit::fit_blend_spec,
            across: crate::blend_fit::blend_across,
            minted: crate::offset_fit::certify_minted,
            certify: crate::offset_fit::certify_offset_over,
        }
    }
}

impl<T: geom_core::Certifies> OffsetFitLane<T> {
    /// Re-derives an approximating surface's certificate against its
    /// own stored description and fit, classified against `tol` — what
    /// tier 3 runs where the certificate's support moved (O5), one
    /// dimension up from `EdgeCurve::recertify`.
    ///
    /// **The tolerance is the RUN's.** The edge machinery re-certifies
    /// every carrier against the run's band and never against a stored
    /// bound, and the surface claim is the same shape: O3 ratifies
    /// `sup ‖S_fit − (S + d·n)‖ ≤ ε_precision`, so verifying it means
    /// measuring against the ε this validation call runs at. The
    /// surface stores no tolerance, so there is no per-surface bound
    /// that could stand in for the ratified one. The band the door
    /// meters read is derived from the same witness inside the door, so
    /// there is no second argument that could name a different ε.
    ///
    /// # Errors
    ///
    /// The fit door's typed refusal, when the re-derivation fails.
    pub fn recertify(
        self,
        approx: &geom::ApproxSurface<T>,
        tol: Tol,
    ) -> Result<geom::FitCertificate, OffsetFitError> {
        (self.certify)(approx.description(), approx.fit(), approx.window(), tol)
    }

    /// Fits the offset of a NURBS operand — the fit door, reached
    /// through the hook so the doors above it stay scalar-generic —
    /// and hands back its spec, which a slot's certifying door
    /// certifies with [`OffsetFitLane::minted`]. Beside it goes the work
    /// factor that the fit needed ([`WorkNeed`]).
    ///
    /// The fit target is the run's ε and arrives as the witness, for
    /// [`OffsetFitLane::recertify`]'s reason: the mint and the
    /// derivation that must later re-establish its claim classify
    /// against the same number by construction. `allowance` is what the
    /// call lets the refinement spend. The certifiers take none: each
    /// measures one fit and refines nothing.
    ///
    /// # Errors
    ///
    /// The fit door's typed refusal (the meters, a rational operand,
    /// a reached cap, a stall).
    pub fn fit_spec(
        self,
        base: std::sync::Arc<NurbsSurface<T>>,
        d: T,
        tol: Tol,
        allowance: WorkAllowance,
    ) -> Result<(geom::SurfaceSpec<T>, WorkNeed), OffsetFitError> {
        (self.fitting)(base, d, tol, allowance)
    }

    /// Fits the band of a blend over a stretch of it
    /// ([`crate::blend_fit`]) and hands back its spec, on the terms of
    /// [`OffsetFitLane::fit_spec`].
    ///
    /// # Errors
    ///
    /// The fit's typed refusal.
    pub fn fit_blend_spec(
        self,
        description: std::sync::Arc<geom::BlendDescription<T>>,
        stretch: SpineStretch<T>,
        tol: Tol,
    ) -> Result<geom::SurfaceSpec<T>, BlendFitError> {
        (self.fitting_blend)(description, stretch, tol)
    }

    /// Describes a blend by the point where its spine crosses a plane
    /// ([`crate::blend_fit::blend_across`]).
    ///
    /// # Errors
    ///
    /// The fit's typed refusal.
    pub fn blend_across(
        self,
        form: geom::BlendForm,
        supports: [geom::BlendSupport<T>; 2],
        length: T,
        near: Point3<f64>,
        plane: (Point3<T>, Vec3<T>),
    ) -> Result<geom::BlendDescription<T>, BlendFitError> {
        (self.across)(form, supports, length, near, plane)
    }
}

/// **A certificate the lane derived, held as the scalar holds a
/// record** ([`Real::Carries`]), beside the classification it was
/// decided at, which is plain data a reader compares with its own run's.
pub type HeldOffsetCertificate<T> = (
    <T as Real>::Carries<geom::FitCertificate>,
    geom::OffsetClassification,
);

/// A derivation that already ran, handed to the scalar to hold
/// ([`Real::certified`]): its `run` returns it and calls no certifying
/// routine.
struct Derived(Result<geom::FitCertificate, OffsetFitError>);

impl<T: Real> geom_core::CertifyHalf<T> for Derived {
    type Record = geom::FitCertificate;
    type Finding = OffsetFitError;

    fn run(self) -> Result<geom::FitCertificate, OffsetFitError> {
        self.0
    }
}

/// `derived`, a derivation at `tol`, held as `T` holds a record, with
/// the classification a derivation at `tol` decides at.
fn held<T: Real>(
    derived: Result<geom::FitCertificate, OffsetFitError>,
    tol: Tol,
) -> Result<HeldOffsetCertificate<T>, OffsetFitError> {
    let classified = crate::offset_fit::run_classification(tol)?;
    Ok((T::certified(Derived(derived))?, classified))
}

impl<T: geom_core::Certifies> OffsetFitLane<T> {
    /// **Whether a finish at `tol` may read a certificate classified
    /// at `classified`** (O5): it was decided at the run's target and
    /// band ([`crate::offset_fit::classified_at_run`]). The caller has
    /// already found its surface support the slot's own.
    pub fn reads(self, classified: geom::OffsetClassification, tol: Tol) -> bool {
        crate::offset_fit::classified_at_run(classified, tol)
    }

    /// **The mint's certifier**, held as the scalar holds a record:
    /// the certificate of a triple [`OffsetFitLane::fit_spec`] just
    /// fitted, a limb's refusal named as the mint's
    /// ([`OffsetFitError::MintLimb`]).
    ///
    /// # Errors
    ///
    /// The fit door's typed refusal on the fresh fit.
    pub fn minted(
        self,
        description: &geom::SurfaceDescription<T>,
        fit: &NurbsSurface<T>,
        window: geom::ApproxWindow,
        tol: Tol,
    ) -> Result<HeldOffsetCertificate<T>, OffsetFitError> {
        held::<T>((self.minted)(description, fit, window, tol), tol)
    }

    /// **The certificate of an offset description's fit, derived on
    /// the given triple**, held as the scalar holds a record: the
    /// certifier a slot's certifying door takes where a surface
    /// arrives from elsewhere (a copy-out's earning).
    /// ([`OffsetFitLane::recertify`] is the same derivation reached
    /// from a surface that already exists, for the validator.)
    ///
    /// The classification tolerance is the run's ε and arrives as the
    /// witness, for [`OffsetFitLane::recertify`]'s reason.
    ///
    /// # Errors
    ///
    /// The fit door's typed refusal, verbatim — a certificate limb
    /// above tolerance, a door meter, a window this derivation does not
    /// cover.
    pub fn remap(
        self,
        description: &geom::SurfaceDescription<T>,
        fit: &NurbsSurface<T>,
        window: geom::ApproxWindow,
        tol: Tol,
    ) -> Result<HeldOffsetCertificate<T>, OffsetFitError> {
        held::<T>((self.certify)(description, fit, window, tol), tol)
    }
}

/// **An [`OffsetFitLane`] as a pass that runs at every scalar holds
/// it**: the lane at a scalar that certifies, [`geom_core::NoLane`] (no
/// values) at one that does not (`geom-core` README, DL5.3). Sealed (`crate::NurbsLaneOf`'s
/// seal); every method is written out below, so the seal is what
/// refuses it:
///
/// ```compile_fail,E0277
/// use std::sync::Arc;
/// use geom::{ApproxSurface, ApproxWindow, NurbsSurface, FitCertificate, SurfaceDescription, SurfaceSpec};
/// use geom_brep::OffsetFitError;
/// use geom_core::{Tol, WorkAllowance, WorkNeed};
/// #[derive(Clone, Copy)]
/// struct Mine;
/// impl geom_brep::OffsetFitLaneOf<f64> for Mine {
///     fn recertify(self, _a: &ApproxSurface<f64>, _t: Tol) -> Result<FitCertificate, OffsetFitError> {
///         unimplemented!()
///     }
///     fn reads(self, _c: geom::OffsetClassification, _t: Tol) -> bool {
///         unimplemented!()
///     }
///     fn fit_spec(self, _b: Arc<NurbsSurface<f64>>, _d: f64, _t: Tol, _w: WorkAllowance) -> Result<(SurfaceSpec<f64>, WorkNeed), OffsetFitError> {
///         unimplemented!()
///     }
///     fn fit_blend_spec(
///         self,
///         _d: Arc<geom::BlendDescription<f64>>,
///         _s: geom_brep::SpineStretch<f64>,
///         _t: Tol,
///     ) -> Result<SurfaceSpec<f64>, geom_brep::BlendFitError> {
///         unimplemented!()
///     }
///     fn blend_across(
///         self,
///         _f: geom::BlendForm,
///         _s: [geom::BlendSupport<f64>; 2],
///         _l: f64,
///         _n: geom_core::Point3<f64>,
///         _p: (geom_core::Point3<f64>, geom_core::Vec3<f64>),
///     ) -> Result<geom::BlendDescription<f64>, geom_brep::BlendFitError> {
///         unimplemented!()
///     }
///     fn minted(
///         self,
///         _d: &SurfaceDescription<f64>,
///         _f: &NurbsSurface<f64>,
///         _w: ApproxWindow,
///         _t: Tol,
///     ) -> Result<(FitCertificate, geom::OffsetClassification), OffsetFitError> {
///         unimplemented!()
///     }
///     fn remap(
///         self,
///         _d: &SurfaceDescription<f64>,
///         _f: &NurbsSurface<f64>,
///         _w: ApproxWindow,
///         _t: Tol,
///     ) -> Result<(FitCertificate, geom::OffsetClassification), OffsetFitError> {
///         unimplemented!()
///     }
/// }
/// ```
pub trait OffsetFitLaneOf<T: Real>: crate::lane_seal::Sealed + Copy + Send + Sync {
    /// [`OffsetFitLane::recertify`].
    ///
    /// # Errors
    /// The lane's own.
    fn recertify(
        self,
        approx: &geom::ApproxSurface<T>,
        tol: Tol,
    ) -> Result<geom::FitCertificate, OffsetFitError>;

    /// [`OffsetFitLane::reads`].
    fn reads(self, classified: geom::OffsetClassification, tol: Tol) -> bool;

    /// [`OffsetFitLane::fit_spec`].
    ///
    /// # Errors
    /// The lane's own.
    fn fit_spec(
        self,
        base: std::sync::Arc<NurbsSurface<T>>,
        d: T,
        tol: Tol,
        allowance: WorkAllowance,
    ) -> Result<(geom::SurfaceSpec<T>, WorkNeed), OffsetFitError>;

    /// [`OffsetFitLane::fit_blend_spec`].
    ///
    /// # Errors
    /// The lane's own.
    fn fit_blend_spec(
        self,
        description: std::sync::Arc<geom::BlendDescription<T>>,
        stretch: SpineStretch<T>,
        tol: Tol,
    ) -> Result<geom::SurfaceSpec<T>, BlendFitError>;

    /// [`OffsetFitLane::blend_across`].
    ///
    /// # Errors
    /// The lane's own.
    fn blend_across(
        self,
        form: geom::BlendForm,
        supports: [geom::BlendSupport<T>; 2],
        length: T,
        near: Point3<f64>,
        plane: (Point3<T>, Vec3<T>),
    ) -> Result<geom::BlendDescription<T>, BlendFitError>;

    /// [`OffsetFitLane::minted`].
    ///
    /// # Errors
    /// The lane's own.
    fn minted(
        self,
        description: &geom::SurfaceDescription<T>,
        fit: &NurbsSurface<T>,
        window: geom::ApproxWindow,
        tol: Tol,
    ) -> Result<HeldOffsetCertificate<T>, OffsetFitError>;

    /// [`OffsetFitLane::remap`].
    ///
    /// # Errors
    /// The lane's own.
    fn remap(
        self,
        description: &geom::SurfaceDescription<T>,
        fit: &NurbsSurface<T>,
        window: geom::ApproxWindow,
        tol: Tol,
    ) -> Result<HeldOffsetCertificate<T>, OffsetFitError>;
}

impl<T: geom_core::Certifies> OffsetFitLaneOf<T> for OffsetFitLane<T> {
    fn recertify(
        self,
        approx: &geom::ApproxSurface<T>,
        tol: Tol,
    ) -> Result<geom::FitCertificate, OffsetFitError> {
        OffsetFitLane::recertify(self, approx, tol)
    }

    fn reads(self, classified: geom::OffsetClassification, tol: Tol) -> bool {
        OffsetFitLane::reads(self, classified, tol)
    }

    fn fit_spec(
        self,
        base: std::sync::Arc<NurbsSurface<T>>,
        d: T,
        tol: Tol,
        allowance: WorkAllowance,
    ) -> Result<(geom::SurfaceSpec<T>, WorkNeed), OffsetFitError> {
        OffsetFitLane::fit_spec(self, base, d, tol, allowance)
    }

    fn fit_blend_spec(
        self,
        description: std::sync::Arc<geom::BlendDescription<T>>,
        stretch: SpineStretch<T>,
        tol: Tol,
    ) -> Result<geom::SurfaceSpec<T>, BlendFitError> {
        OffsetFitLane::fit_blend_spec(self, description, stretch, tol)
    }

    fn blend_across(
        self,
        form: geom::BlendForm,
        supports: [geom::BlendSupport<T>; 2],
        length: T,
        near: Point3<f64>,
        plane: (Point3<T>, Vec3<T>),
    ) -> Result<geom::BlendDescription<T>, BlendFitError> {
        OffsetFitLane::blend_across(self, form, supports, length, near, plane)
    }

    fn minted(
        self,
        description: &geom::SurfaceDescription<T>,
        fit: &NurbsSurface<T>,
        window: geom::ApproxWindow,
        tol: Tol,
    ) -> Result<HeldOffsetCertificate<T>, OffsetFitError> {
        OffsetFitLane::minted(self, description, fit, window, tol)
    }

    fn remap(
        self,
        description: &geom::SurfaceDescription<T>,
        fit: &NurbsSurface<T>,
        window: geom::ApproxWindow,
        tol: Tol,
    ) -> Result<HeldOffsetCertificate<T>, OffsetFitError> {
        OffsetFitLane::remap(self, description, fit, window, tol)
    }
}

impl<T: Real> OffsetFitLaneOf<T> for geom_core::NoLane {
    fn recertify(
        self,
        _approx: &geom::ApproxSurface<T>,
        _tol: Tol,
    ) -> Result<geom::FitCertificate, OffsetFitError> {
        match self {}
    }

    fn reads(self, _classified: geom::OffsetClassification, _tol: Tol) -> bool {
        match self {}
    }

    fn fit_spec(
        self,
        _base: std::sync::Arc<NurbsSurface<T>>,
        _d: T,
        _tol: Tol,
        _allowance: WorkAllowance,
    ) -> Result<(geom::SurfaceSpec<T>, WorkNeed), OffsetFitError> {
        match self {}
    }

    fn fit_blend_spec(
        self,
        _description: std::sync::Arc<geom::BlendDescription<T>>,
        _stretch: SpineStretch<T>,
        _tol: Tol,
    ) -> Result<geom::SurfaceSpec<T>, BlendFitError> {
        match self {}
    }

    fn blend_across(
        self,
        _form: geom::BlendForm,
        _supports: [geom::BlendSupport<T>; 2],
        _length: T,
        _near: Point3<f64>,
        _plane: (Point3<T>, Vec3<T>),
    ) -> Result<geom::BlendDescription<T>, BlendFitError> {
        match self {}
    }

    fn minted(
        self,
        _description: &geom::SurfaceDescription<T>,
        _fit: &NurbsSurface<T>,
        _window: geom::ApproxWindow,
        _tol: Tol,
    ) -> Result<HeldOffsetCertificate<T>, OffsetFitError> {
        match self {}
    }

    fn remap(
        self,
        _description: &geom::SurfaceDescription<T>,
        _fit: &NurbsSurface<T>,
        _window: geom::ApproxWindow,
        _tol: Tol,
    ) -> Result<HeldOffsetCertificate<T>, OffsetFitError> {
        match self {}
    }
}

/// **The door's WIRING, field by field** — the row that says which
/// free function each limb of [`OffsetFitLane::fit`] is, rather than
/// what that function answered.
///
/// Why a wiring row compares pointers rather than outputs:
/// `crates/topo/tests/certified_enclosure_impl_census.rs`'s module doc.
///
/// The door is formed at `f64` alone — its one constructor is concrete
/// — so its helper is not generic and its roster is one row.
/// `topo`'s `certified_enclosure_impl_census` counts the door values
/// in the tree against its roster of helpers, this one included.
#[cfg(test)]
mod wiring_rows {
    use super::OffsetFitLane;

    /// `Ok(())` when every limb holds its routine; otherwise the name
    /// of the first field that does not.
    fn holds_the_offset_fit() -> Result<(), &'static str> {
        let lane = OffsetFitLane::fit();
        if !std::ptr::fn_addr_eq(
            lane.fitting,
            crate::offset_fit::fit_offset_spec as fn(_, _, _, _) -> _,
        ) {
            return Err("fitting is not `offset_fit::fit_offset_spec`");
        }
        if !std::ptr::fn_addr_eq(
            lane.fitting_blend,
            crate::blend_fit::fit_blend_spec as fn(_, _, _) -> _,
        ) {
            return Err("fitting_blend is not `blend_fit::fit_blend_spec`");
        }
        if !std::ptr::fn_addr_eq(
            lane.across,
            crate::blend_fit::blend_across as fn(_, _, _, _, _) -> _,
        ) {
            return Err("across is not `blend_fit::blend_across`");
        }
        if !std::ptr::fn_addr_eq(
            lane.minted,
            crate::offset_fit::certify_minted as fn(_, _, _, _) -> _,
        ) {
            return Err("minted is not `offset_fit::certify_minted`");
        }
        if !std::ptr::fn_addr_eq(
            lane.certify,
            crate::offset_fit::certify_offset_over as fn(_, _, _, _) -> _,
        ) {
            return Err("certify is not `offset_fit::certify_offset_over`");
        }
        Ok(())
    }

    #[test]
    fn f64_is_wired_to_the_offset_fit() {
        assert_eq!(
            holds_the_offset_fit(),
            Ok(()),
            "`OffsetFitLane::<f64>::fit()` holds something other than its own routines"
        );
    }
}
