fn semi(k: &dyn Conic<f64>) -> (Vec3<f64>, Vec3<f64>) { k.semi_axis_vectors() }
fn basis(k: &dyn Conic<f64>) -> (Vec3<f64>, Vec3<f64>) { (k.u_ref(), k.v_ref()) }
