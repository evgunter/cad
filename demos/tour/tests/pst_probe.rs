//! STAGE-1 MEASUREMENT. Does not ship.
use pncad::geom_core::Tol;
use pncad::mesh::pst_probe::{Mode, drain, set};

#[test]
#[ignore = "stage-1 measurement"]
fn pst_teapot() {
    let tol = Tol::witness();
    let body = demo_tour::teapot::pst_potted(tol);
    println!("BODY teapot joined (eps {:e})", tol.eps());
    for mode in [Mode::Lift, Mode::Sampled, Mode::Adaptive] {
        for delta in [2e-2, 5e-3, 1e-3, 2e-4] {
            set(mode);
            let started = std::time::Instant::now();
            let got = match pncad::mesh::tessellate(&body, delta, tol) {
                Ok(m) => format!(
                    "MESHED tris={} closed={:?} wound={:?}",
                    pncad::mesh::validate::triangle_count(&m),
                    pncad::mesh::validate::check_mesh(&m).is_ok(),
                    pncad::mesh::validate::check_winding(&m).is_ok()
                ),
                Err(e) => format!("{e:?}").chars().take(260).collect(),
            };
            set(Mode::Off);
            println!("  {mode:?} δ={delta:e}: {got} [{:.2}s]", started.elapsed().as_secs_f64());
            let log = drain();
            if mode == Mode::Lift && delta == 5e-3 {
                for l in log {
                    println!("    {l}");
                }
            }
        }
    }
}
