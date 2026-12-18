//! Reviewer's cone-wedge probe (P6): near-cylinder frustum wedges through `sweep::revolve`.
use geom_core::Tol;
fn main() {
    let tol = Tol::witness();
    for &(r0, r1, h) in &[(1.0, 1.000_000_1, 1.0), (1.0, 1.000_01, 1.0), (1.0, 1.001, 1.0), (0.5, 1.0, 2.0), (1.0e-2, 2.0e-2, 1.0e3), (1.0, 1.000_000_01, 1.0), (10.0, 10.000_001, 3.0)] {
        for theta in [0.3, 2.0, -1.0] {
            let got = std::panic::catch_unwind(|| {
                match sweep::test_support::try_revolved_about_y_at::<f64>(
                    sweep::test_support::corners(&[(r0, 0.0), (r1, h), (r0, h)]),
                    sweep::Revolution::Partial(theta),
                    tol,
                ) {
                    Ok(body) => { let _ = sweep::test_support::at_rest(&body, tol); format!("built faces={}", body.faces().count()) }
                    Err(e) => format!("REFUSED {}", format!("{e:?}").chars().take(200).collect::<String>()),
                }
            });
            println!("{r0}..{r1} h={h} theta={theta}\t{}", got.unwrap_or_else(|_| "PANICKED (finish refused)".into()));
        }
    }
}
