//! Where a fitted face's volume spends its time.
use crate::proxy::{Join, Said, Slot, env, finish, proxy};
use crate::witness::tol;
use geom::Surface;
use std::time::Instant;

#[test]
fn cost_of_a_fitted_face() {
    let join = if env("SMOOTH", 0) == 1 {
        Join::Smooth
    } else {
        Join::Creased
    };
    let p = proxy(join, 0.0, env("SPANS", 32), Slot::Approx, Said::Iso).unwrap();
    let sk = p.body.get_face(p.band).unwrap().surface;
    let _ = sk;
    let band = geom_core::Band::linear(tol()).unwrap();
    match p.body.face_surface(p.band).unwrap().clone() {
        Surface::Approx(a) => {
            let (ku, kv) = (a.fit().knots_u_f64_interim(), a.fit().knots_v_f64_interim());
            println!(
                "approx: {} x {} points, degree {} x {}",
                ku.control_count(),
                kv.control_count(),
                ku.degree(),
                kv.degree()
            );
            let t = Instant::now();
            let c = geom_brep::recertify_approx_at(&a, tol().eps(), band);
            println!("CERTIFY {:?} ok={}", t.elapsed(), c.is_ok());
        }
        _ => println!("the same fit as a plain Nurbs"),
    }
    let b = finish(&p).unwrap();
    for _ in 0..2 {
        let t = Instant::now();
        crate::consumers::measure(&b).unwrap();
        println!("MASS {:?}", t.elapsed());
    }
}
