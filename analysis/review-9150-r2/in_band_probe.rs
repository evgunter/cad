
/// Review 9150-r2 probe (not a row): the noise reading and the door's
/// answer on the radius family, head vs main.
#[test]
fn review_9150_r2_noise_family() {
    for rho in [300.0, 500.0, 700.0, 1000.0, 1200.0, 1500.0, 3000.0] {
        for (depth, g, b) in [(-1e-6, 1.1, 0.7), (-1e-5, 0.4, 0.2), (-3e-7, 1.3, 1.1)] {
            let eps = 1e-9;
            let band = Band::new(eps, 10.0 * eps).unwrap();
            let c = tangent_circle(1.0, rho, depth, g, b);
            let noise = noise_reading(&c, 1.0);
            let meter = decide(LADDER_ROWS.noise(), Margin::of(noise), band);
            let truth = exact::truth(&c, &wall(1.0));
            let got = conic_quadric_roots(&c, -1.0, 1.0, &wall(1.0), band);
            let verdict = match &got {
                Ok(Ok(CircleRoots::Certified(found))) => {
                    let worst = found.roots().iter().map(|&t| truth.roots.iter().map(|&x| arc_between(t, x, rho)).fold(f64::INFINITY, f64::min)).fold(0.0, f64::max);
                    format!("certified {} (truth {}), worst off {worst:e}", found.roots().len(), truth.roots.len())
                }
                other => format!("{other:?}").chars().take(90).collect(),
            };
            println!("NOISE rho {rho} depth {depth:e}: noise {noise:e} meter {meter:?} -> {verdict}");
        }
    }
}
