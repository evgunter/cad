fn semi(k: &dyn Conic<f64>) -> (Vec3<f64>, Vec3<f64>) { k.semi_diameters() }
fn basis(k: &dyn Conic<f64>) -> (Vec3<f64>, Vec3<f64>) { k.plane_basis() }
