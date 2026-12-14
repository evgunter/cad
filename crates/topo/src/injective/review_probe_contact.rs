// REVIEW PROBES (reviewer lane, PR 8634): included into `contact_depth_rows`.

/// The torus `(2, ½)` about `z`, turned by `q`, its top circle the side
/// `v = π/2` of the cell `u ∈ x`, `v ∈ [π/2, π/2 + ½]`.
fn review_torus(q: &dyn Fn(Vec3<Interval>) -> Vec3<Interval>) -> Surface<Interval> {
    Surface::Torus {
        frame: geom::Frame::new(
            Point3::origin() + q(v3(0.0, 0.0, 0.0)),
            q(v3(0.0, 0.0, 1.0)),
            q(v3(1.0, 0.0, 0.0)),
        ),
        ring: geom::RingTorus::fixture(iv0(2.0), iv0(0.5), Tol::witness()),
    }
}

fn review_top(s: &Surface<Interval>, x: (f64, f64)) -> Presented<'_> {
    let top = core::f64::consts::FRAC_PI_2;
    Presented {
        surface: s,
        map: Map::Chart,
        x,
        y: (top, top + 0.5),
        zero: Zero::Side(
            Side::YLo,
            Along {
                edges: vec![key(1)],
                ..Along::default()
            },
        ),
        corner: false,
        cache: Cache::default(),
    }
}

/// PROBE (claim 2): `sine_along` over a piece encloses the true rate at
/// every sampled point of the piece: the torus's top circle against a
/// plane whose normal is tilted `β` off `z` toward `x`, where the true
/// sine along the circle is `∓sin β·cos u`. Also prints the enclosure's
/// width against the piece's at `β = 0`.
#[test]
fn review_sine_along_encloses_the_true_rate() {
    for (pose, q) in [("still", &still as &dyn Fn(_) -> _), ("turned", &turned)] {
        let torus = review_torus(q);
        for beta in [0.0_f64, 1e-9, 1e-6, 1e-3, 0.3, 1.2] {
            let psi = Psi::Carrier(Implicit::Plane {
                o: Point3::origin() + q(v3(0.0, 0.0, 0.5)),
                n: q(v3(beta.sin(), 0.0, beta.cos())),
            });
            // The sign convention, off the first point.
            let whole = review_top(&torus, (0.0, 6.0));
            let at0 = sine_along(&psi, &whole, Side::YLo, (0.0, 0.0));
            eprintln!("REVIEW torus {pose} β={beta}: at0={at0:?}");
            let Some(at0) = at0 else { continue };
            let sgn = if at0.hi() < 0.0 { 1.0 } else { -1.0 };
            let truth = |u: f64| sgn * (-(beta.sin()) * u.cos());
            for w in [3.0, 1.0, 0.5, 0.1, 1e-3, 1e-7] {
                for a in [0.0, 0.3, 1.7, 2.9] {
                    let t = (a, a + w);
                    let Some(enc) = sine_along(&psi, &whole, Side::YLo, t) else {
                        eprintln!("REVIEW torus {pose} β={beta} piece {t:?}: reads nothing");
                        continue;
                    };
                    if a == 0.3 {
                        eprintln!("REVIEW encl {pose} β={beta:e} w={w:e}: width {:e}", enc.hi() - enc.lo());
                    }
                    for k in 0..=40 {
                        let u = a + w * f64::from(k) / 40.0;
                        let tv = truth(u);
                        let slack = 4.0 * f64::EPSILON * (1.0 + tv.abs());
                        assert!(
                            enc.lo() <= tv + slack && tv - slack <= enc.hi(),
                            "{pose} β={beta} piece {t:?} u={u}: {enc:?} misses {tv:e}"
                        );
                    }
                    if beta == 0.0 && a == 0.3 {
                        eprintln!("REVIEW width {pose} w={w:e}: {:e}", enc.hi() - enc.lo());
                    }
                }
            }
        }
    }
}

/// PROBE (claim 1): wherever `contact_depth` reads `Within` on the tilted
/// cylinder leaving the plane INTO it (`α < 0`, the crossing side), no
/// sampled point of the cell lies deeper than the band's zero on the
/// wrong side. Prints which fractions of the band read within.
#[test]
fn review_no_within_cell_crosses_deeper_than_the_band() {
    let eps = band().zero();
    for (pose, q) in [("still", &still as &dyn Fn(_) -> _), ("turned", &turned)] {
        for r in [0.25, 1.0, 4.0] {
            for w in [0.05, 0.25, 1.0] {
                for f in [0.1, 0.5, 0.9, 0.99, 1.01, 1.5, 3.0] {
                    // depth at the ruling's own curvature: f·ε.
                    let alpha = -((f * eps * 2.0 / r).sqrt().asin());
                    let got = read(r, alpha, w, q);
                    let (psi, s) = (floor(q), tilted(r, alpha, q));
                    let p = piece(&s, w);
                    let mut deepest = 0.0_f64;
                    for k in 0..=4000 {
                        let u = w * f64::from(k) / 4000.0;
                        let v = psi.value(p.image((u, u), (0.5, 0.5))).unwrap();
                        // The cylinder curves toward +ψ; the wrong side is −ψ
                        // (or +ψ if the pose flipped: take the side of the far end).
                        deepest = deepest.min(v.lo()).min(-v.hi().max(0.0) * 0.0);
                    }
                    let far = psi.value(p.image((w, w), (0.5, 0.5))).unwrap();
                    eprintln!(
                        "REVIEW depth {pose} R={r} w={w} f={f}: {got:?} deepest={deepest:e} far={:e} true={:e}",
                        far.lo(),
                        r * (1.0 - alpha.cos())
                    );
                    if got == Depth::Within {
                        assert!(
                            deepest >= -eps * (1.0 + 1e-6),
                            "{pose} R={r} w={w} f={f}: Within but {deepest:e} deep"
                        );
                    }
                }
            }
        }
    }
}

/// The sheet `(u, v) ↦ (u, v, (u − ½)·v²)`: tangent to the plane `z = 0`
/// along its side `v = 0`, its curvature off the plane `2·(u − ½)`,
/// changing sign ALONG the contact at `u = ½`, where the sheet crosses
/// the plane along the line `u = ½`.
fn review_twist() -> Surface<Interval> {
    use geom_core::spline::{KnotVector, Knots};
    let knots = |degree: usize, at: Vec<f64>| {
        Knots::from(KnotVector::clamped(at, degree).unwrap()).lift(Interval::from_f64)
    };
    let points = [0.0, 1.0]
        .iter()
        .flat_map(|&u: &f64| {
            let c = u - 0.5;
            [p3(u, 0.0, 0.0), p3(u, 0.5, 0.0), p3(u, 1.0, c)]
        })
        .collect();
    Surface::Nurbs(std::sync::Arc::new(
        geom::NurbsSurface::new(
            knots(1, vec![0.0, 0.0, 1.0, 1.0]),
            knots(2, vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            points,
            vec![iv0(1.0); 6],
        )
        .unwrap(),
    ))
}

/// PROBE (claim 8, fixture level): a relative curvature changing sign
/// ALONG a contact. A cell holding `u = ½` must never read `Within`.
#[test]
fn review_a_curvature_changing_sign_along_the_contact_is_never_within() {
    let s = review_twist();
    let psi = Psi::Carrier(Implicit::Plane {
        o: p3(0.0, 0.0, 0.0),
        n: v3(0.0, 0.0, 1.0),
    });
    let ask = |x: (f64, f64)| {
        let p = Presented {
            surface: &s,
            map: Map::Chart,
            x,
            y: (0.0, 0.2),
            zero: Zero::Side(
                Side::YLo,
                Along {
                    edges: vec![key(1)],
                    ..Along::default()
                },
            ),
            corner: false,
            cache: Cache::default(),
        };
        let kappa = curving(&psi, &p, band());
        let got = kappa.map(|k| contact_depth(&psi, &p, k, band()));
        let m = geom::mid_param(x.0, x.1);
        eprintln!(
            "REVIEW twist point m={m}: sine={:?} here={:?} jet={:?}",
            sine_along(&psi, &p, Side::YLo, (m, m)),
            curving_on(&psi, &p, Axis::V, ((m, m), (0.0, 0.0))),
            p.jet_on((m, m), (0.0, 0.0)),
        );
        eprintln!("REVIEW twist {x:?}: kappa={kappa:?} got={got:?}");
        got
    };
    for x in [(0.0, 1.0), (0.3, 0.6), (0.45, 0.5), (0.5, 0.75), (0.499, 0.5001), (0.25, 0.75)] {
        assert_ne!(ask(x), Some(Depth::Within), "{x:?} holds the sign change");
    }
    for x in [(0.0, 0.4), (0.6, 1.0)] {
        assert_eq!(ask(x), Some(Depth::Within), "{x:?} is one sign");
    }
}

/// The sheet `(u, v) ↦ (u, v, v²/2)`: a parabolic cylinder tangent to the
/// plane `z = 0` along its side `v = 0`, its curvature off the plane 1
/// everywhere. A valid tangent contact of exact zero rate.
fn review_trough() -> Surface<Interval> {
    use geom_core::spline::{KnotVector, Knots};
    let knots = |degree: usize, at: Vec<f64>| {
        Knots::from(KnotVector::clamped(at, degree).unwrap()).lift(Interval::from_f64)
    };
    let points = [0.0, 1.0]
        .iter()
        .flat_map(|&u: &f64| [p3(u, 0.0, 0.0), p3(u, 0.5, 0.0), p3(u, 1.0, 0.5)])
        .collect();
    Surface::Nurbs(std::sync::Arc::new(
        geom::NurbsSurface::new(
            knots(1, vec![0.0, 0.0, 1.0, 1.0]),
            knots(2, vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            points,
            vec![iv0(1.0); 6],
        )
        .unwrap(),
    ))
}

/// PROBE (claim 3): on a spline chart the contact's "point" is read off
/// the whole rectangle's jet (`Presented::jet_on`'s flat-box arm), so a
/// valid exactly tangent contact refuses AT ONCE over a wide cell and is
/// read `Within` over a smaller cell holding the same point.
#[test]
fn review_a_spline_charts_point_read_is_the_rectangles() {
    let s = review_trough();
    let psi = Psi::Carrier(Implicit::Plane {
        o: p3(0.0, 0.0, 0.0),
        n: v3(0.0, 0.0, 1.0),
    });
    let mut seen = Vec::new();
    for h in [0.2, 2e-2, 2e-3, 2e-4, 2e-5, 2e-6] {
        let p = Presented {
            surface: &s,
            map: Map::Chart,
            x: (0.25, 0.75),
            y: (0.0, h),
            zero: Zero::Side(
                Side::YLo,
                Along {
                    edges: vec![key(1)],
                    ..Along::default()
                },
            ),
            corner: false,
            cache: Cache::default(),
        };
        let kappa = curving(&psi, &p, band()).expect("the side lies on the plane");
        let point = sine_along(&psi, &p, Side::YLo, (0.5, 0.5));
        let got = contact_depth(&psi, &p, kappa, band());
        let end = end_parted(
            &psi,
            &Presentation::Of(Box::new(Presented {
                surface: &s,
                map: Map::Chart,
                x: (0.25, 0.75),
                y: (0.0, h),
                zero: Zero::Side(
                    Side::YLo,
                    Along {
                        edges: vec![key(1)],
                        ..Along::default()
                    },
                ),
                corner: false,
                cache: Cache::default(),
            })),
            (key(1), &[], &[(key(1), Some(crate::EdgeClass::End(geom_brep::WedgeEnd::Cusp)))]),
            band(),
        );
        // The base's criterion (72682e4ba2 `end_parted`/`curves_off`): the
        // curvature's least magnitude as a sagitta at tier 3's run, decided
        // past the band; no rate read.
        let base = |run: f64| {
            definite_as(
                SELF_INTERSECTION_SECOND_ORDER,
                Margin::sagitta(kappa.abs(), geom_core::test_support::fixture_lever(iv0(run))),
                band(),
            ) == Some(Sign::Positive)
        };
        eprintln!("REVIEW trough h={h:e}: base criterion at run 1 m: {}, at 5 mm: {}", base(1.0), base(5e-3));
        eprintln!(
            "REVIEW trough h={h:e}: kappa=[{:e},{:e}] one_sign={} point_sine={point:?} contact_depth={got:?} end_parted={end:?}",
            kappa.lo(),
            kappa.hi(),
            curves_off(kappa)
        );
        seen.push((h, got));
    }
    assert!(
        seen.iter().all(|(_, d)| !matches!(d, Depth::Refuse(_))),
        "a valid tangent contact refused at its point on some cell: {seen:?}"
    );
}
