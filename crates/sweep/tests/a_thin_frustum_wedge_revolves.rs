//! **A thin frustum's wedge revolves and finishes.** The triangle
//! `(1, 0) – (1 + 1e-7, 1) – (1, 1)` revolved `0.3` rad about `+y`: a
//! cone wall of half-angle about `1e-7`, its apex `1e7` below, beside the
//! cylinder `r = 1` it shares its bottom rim with, the two `1e-7` apart at
//! the top. The cylinder's top arc is read off the cone's carrier along
//! the circle ([`geom::cover::arc_off_cone_or_torus`]) from the axis point
//! level with it: read from the apex, its floor was lost to cancellation
//! and the at-rest gate's part reading spent its run cuts
//! (`work/embedgate/a-thin-frustum-revolve-refuses-the-gates-at-rest-question-on-mains-run-cut-budget.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::revolve_common::{axis_y, validated};
use geom::Surface;
use geom_core::{Point2, Tol};
use profile::{ProfileLoop, RawLoop as _};
use sweep::{Revolution, revolve};
use topo::{validate, validate_closed};

#[test]
fn a_thin_frustums_wedge_revolves_and_finishes_with_its_cone_wall() {
    let lp = ProfileLoop::polygon([
        Point2::new(1.0, 0.0),
        Point2::new(1.000_000_1, 1.0),
        Point2::new(1.0, 1.0),
    ]);
    let got = revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Partial(0.3),
        Tol::witness(),
    );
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
