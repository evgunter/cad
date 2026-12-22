//! **A thin frustum's wedge revolves and finishes.** The triangle
//! `(1, 0) – (1 + 1e-7, 1) – (1, 1)` revolved `0.3` rad about `+y`: a
//! cone wall of half-angle about `1e-7`, its apex `1e7` below, beside the
//! cylinder `r = 1` it shares its bottom rim with, the two `1e-7` apart at
//! the top. The cylinder's top arc is read off the cone's carrier along
//! the circle ([`geom::cover::arc_off_cone_or_torus`]) from the axis point
//! level with it as well as from the apex, where its floor is lost to
//! cancellation and the at-rest gate's part reading would spend its run
//! cuts
//! (`work/embedgate/a-thin-frustum-revolve-refuses-the-gates-at-rest-question-on-mains-run-cut-budget.md`).
//!
//! At an ε whose linear band holds the profile's top segment, about
//! `1e-7` long, in its zero, the segment is degenerate and the profile
//! refuses it before any revolve is asked.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::revolve_common::axis_y;
use geom::Surface;
use geom_core::{Band, Point2, Tol};
use profile::{Profile, ProfileError, ProfileLoop, RawLoop as _, SketchPlane};
use sweep::{Revolution, revolve};
use topo::{validate, validate_closed};

#[test]
fn a_thin_frustums_wedge_revolves_and_finishes_with_its_cone_wall() {
    let lp = ProfileLoop::polygon([
        Point2::new(1.0, 0.0),
        Point2::new(1.000_000_1, 1.0),
        Point2::new(1.0, 1.0),
    ]);
    let tol = Tol::witness();
    let validated = Profile::new(SketchPlane::xy(), vec![lp]).validate(tol);
    // The band the profile reads a segment's length on (`Band::linear`,
    // its `vertex_separation` decision): zero at or under its zero, past
    // its escalation definite.
    let band = Band::linear(tol).unwrap();
    let top = 1.000_000_1_f64 - 1.0;
    if top <= band.zero() {
        assert!(
            matches!(validated, Err(ProfileError::DegenerateSegment(_))),
            "the top segment is degenerate in the band's zero: {validated:?}"
        );
        return;
    }
    assert!(
        top > band.escalate(),
        "the top segment is past the band at every other leg: {top:e} against {:e}",
        band.escalate()
    );
    let profile = validated.unwrap_or_else(|e| panic!("the profile validates: {e:?}"));
    let got = revolve(&profile, axis_y(), Revolution::Partial(0.3), tol);
    let r = got.unwrap_or_else(|e| panic!("the wedge finishes: {e:?}"));
    validate(&r.body)
        .and_then(|()| validate_closed(&r.body))
        .unwrap_or_else(|e| panic!("a valid closed body: {e:?}"));
    let body = r.body.into_body();
    let cones = body
        .faces()
        .filter(|(f, _)| matches!(body.face_surface(*f), Ok(Surface::Cone { .. })))
        .count();
    assert_eq!(cones, 1, "its oblique wall is a cone");
}
