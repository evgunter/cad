//! **The impeller's ring is a pattern writer's call, and its blades
//! stand where the angle between them says**: every corner of the
//! product held to the closed form, and the volume with them.

#[allow(clippy::expect_used, clippy::panic)]
mod tests {
    use demo_tour::impeller::{BLADE_H, BLADE_R1, BLADE_T, BLADE_Z0, HUB_R, gallery_document};
    use pncad::document::{
        CancelToken, DocEdit, EvalOptions, FreeValue, VarName, apply, evaluate, product,
    };
    use pncad::geom_core::Tol;
    use pncad::topo::{Body, mass_properties};

    /// Where a blade's two upright faces cross the hub's wall, and where
    /// they end, at both of its heights, for each of `blades` blades.
    fn corners(blades: i64) -> Vec<[f64; 3]> {
        let at_the_wall = (HUB_R * HUB_R - BLADE_T * BLADE_T).sqrt();
        let mut corners = Vec::new();
        for k in 0..blades {
            #[allow(clippy::cast_precision_loss)]
            let (sin, cos) = (std::f64::consts::TAU * k as f64 / blades as f64).sin_cos();
            for x in [at_the_wall, BLADE_R1] {
                for y in [-BLADE_T, BLADE_T] {
                    for z in [BLADE_Z0, BLADE_Z0 + BLADE_H] {
                        corners.push([x * cos - y * sin, x * sin + y * cos, z]);
                    }
                }
            }
        }
        corners
    }

    /// At the scene's first count, and at seven blades, where all but one
    /// meet the hub's round wall away from its seams: each corner is a
    /// vertex of the product once, blade 1 is one step
    /// counterclockwise of blade 0, every vertex off the hub is one of
    /// them, and the volume is the closed form.
    #[test]
    fn every_blade_stands_at_its_own_turn_of_the_first() {
        let tol = Tol::witness();
        let first = gallery_document(tol);
        let ring = first
            .placements()
            .into_iter()
            .find(|&p| {
                matches!(
                    pncad::pattern::recognise(&first, p),
                    Some(pncad::pattern::Recognised::Circular { .. })
                )
            })
            .expect("the ring reads back as a ring");
        for blades in [6, 7] {
            let doc = apply(
                &first,
                &DocEdit::SetVarValue {
                    var: VarName::from_static("blades").into(),
                    value: FreeValue::Count(blades),
                },
                tol,
            )
            .expect("the blade count edits")
            .doc;
            let evaluation = evaluate::<f64>(
                &doc,
                None,
                &CancelToken::new(),
                &EvalOptions::default(),
                tol,
            )
            .expect("nothing stops the run");
            let points = |body: &Body<f64>| -> Vec<[f64; 3]> {
                body.points().map(|(_, p)| [p.x, p.y, p.z]).collect()
            };
            let near = |a: &[f64; 3], b: &[f64; 3]| (0..3).all(|i| (a[i] - b[i]).abs() < 1e-9);
            let corners = corners(blades);

            // Blade 1 on its own, by its index: the ring turns
            // counterclockwise about `+z`. The product below is the same
            // set of blades whichever way it turns.
            let one = evaluation
                .stand(ring)
                .expect("the ring evaluates")
                .family()
                .expect("the ring is a family of blades")
                .bodies(0)
                .expect("each blade is a body")
                .body_at(1)
                .expect("the ring has a second blade");
            let one = pncad::export::body_in_space(one, tol).expect("it composes into its space");
            let one = points(&one);
            for corner in corners[8..16]
                .iter()
                .filter(|c| c[0].hypot(c[1]) > HUB_R + 1e-9)
            {
                assert!(
                    one.iter().any(|p| near(p, corner)),
                    "{blades} blades: blade 1 ends at {corner:?}, and it holds {one:?}"
                );
            }

            let body = product(&doc, &evaluation, tol).expect("gathers");
            let points = points(&body);
            for corner in &corners {
                assert_eq!(
                    points.iter().filter(|p| near(p, corner)).count(),
                    1,
                    "{blades} blades: one vertex stands at {corner:?}"
                );
            }
            for p in &points {
                assert!(
                    p[0].hypot(p[1]) < HUB_R + 1e-9 || corners.iter().any(|c| near(p, c)),
                    "{blades} blades: {p:?} is a blade's corner"
                );
            }

            let volume = mass_properties(
                &demo_tour::booleans::at_rest(&body, tol),
                tol,
                demo_tour::printed(),
            )
            .expect("mass")
            .enclosure
            .volume;
            let want = demo_tour::impeller::volume(blades);
            assert!(
                (volume - want).abs() < 1e-9,
                "{blades} blades: the volume is {volume}, and the closed form is {want}"
            );
        }
    }
}
