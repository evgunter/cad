//! Review probe of PR 11243: whether the Booleans build a thorn in a gap.
use super::*;
use crate::boolean::{BooleanResult, union};
use crate::test_support::Finishing;
use geom_core::Affine3;

type Fin = crate::AtRestBody<f64>;

fn brick(lo: [f64; 3], hi: [f64; 3], by: Affine3<f64>) -> Body<f64> {
    let b = mapped_cube::<f64>(
        |u, v, w| {
            Point3::new(
                lo[0] + (hi[0] - lo[0]) * u,
                lo[1] + (hi[1] - lo[1]) * v,
                lo[2] + (hi[2] - lo[2]) * w,
            )
        },
        Tol::witness(),
    );
    let by = geom_core::test_support::rigid(&by, Tol::witness());
    crate::transform_rigid(&b, &by).unwrap()
}

fn join(what: &str, a: &Fin, b: &Fin) -> Option<Fin> {
    match union(a, b, Tol::witness()) {
        Ok(BooleanResult::Body(b)) => {
            let body = b.body;
            eprintln!("OP {what}: built, {} solids", body.solids.len());
            Some(body)
        }
        Ok(BooleanResult::Empty) => {
            eprintln!("OP {what}: empty");
            None
        }
        Err(e) => {
            let s = format!("{e:?}");
            eprintln!("OP {what}: refused {}", &s[..s.len().min(900)]);
            None
        }
    }
}

#[test]
fn booleans_try_to_build_a_thorn_in_a_gap() {
    let tol = Tol::witness();
    let (x, y, z, o) = (
        Vec3::unit_x(),
        Vec3::unit_y(),
        Vec3::unit_z(),
        Point3::origin(),
    );
    let turned = |deg: f64| Affine3::rotation_about_axis(o, x, -deg.to_radians());
    let axes = |a, b, c| Affine3::from_parts(geom_core::Mat3::from_cols(a, b, c), Vec3::zero());
    let put = |part: &Body<f64>, by: Affine3<f64>| {
        crate::transform_rigid(part, &geom_core::test_support::rigid(&by, tol)).unwrap()
    };
    let id = Affine3::identity();
    let half = crate::tier3_tests::half_disc;
    let (r, h) = (0.8, 0.7);
    let up = turned(60.0) * axes(-x, y, -z);
    let low = half(r, h, (-r, 0.0, -h), false, tol).finished("low", tol);
    let high = put(&half(r, h, (-r, 0.0, 0.0), false, tol), up).finished("high", tol);
    match crate::props::AtRestPolicy::finish(crate::Built::of(resting_thorn(o)), tol) {
        Ok(_) => eprintln!("OP the thorn alone: finished"),
        Err(e) => {
            eprintln!("OP the thorn alone is refused: {e:?}");
        }
    }
    // The gap alone: two posts that touch at their tips.
    if let Some(posts) = join("low + high", &low, &high) {
        eprintln!(
            "OP posts: {} vertices at the tip",
            posts
                .vertices()
                .filter(|(_, v)| (posts.points[v.point] - o).norm() < 1e-9)
                .count()
        );
    }
    {
        let low_arm = brick([-1.0, -3.5, -0.5], [-0.6, 0.2, -0.2], id).finished("arm", tol);
        let high_arm = brick([-1.0, -7.5, 0.2], [-0.6, 0.2, 0.5], up).finished("arm", tol);
        let slab = brick([-2.0, -5.0, -6.0], [2.0, -3.0, 8.0], id).finished("slab", tol);
        let a = join("low + arm", &low, &low_arm).and_then(|a| join("low arm + slab", &a, &slab));
        let b = join("high + arm", &high, &high_arm);
        if let (Some(a), Some(b)) = (a, b) {
            join("U of posts, touching itself at the tips", &a, &b);
        }
    }
    // Two thorns tip to tip: a bar less a cylinder tangent to its edge from
    // inside, the tips at the origin.
    let a = 2.5_f64;
    let d = std::f64::consts::FRAC_1_SQRT_2;
    let rr = a / d;
    let bar = brick([-1.5, 0.0, 0.0], [1.5, 0.5, 0.5], id).finished("bar", tol);
    let to = Vec3::new(0.0, -d, -d);
    let along = Vec3::new(0.0, d, -d);
    let tool = put(
        &half(rr, 10.0, (0.0, 0.0, -5.0), false, tol),
        Affine3::translation(-to * rr) * axes(to.cross(along), to, along),
    )
    .finished("tool", tol);
    let two = match crate::boolean::subtract(&bar, &tool, tol) {
        Ok(BooleanResult::Body(b)) => {
            eprintln!(
                "OP bar - tangent cylinder: built, {} solids, {} faces",
                b.body.solids.len(),
                b.body.faces().count()
            );
            b.body
        }
        Ok(_) => return eprintln!("OP bar - cylinder: empty"),
        Err(e) => {
            let s = format!("{e:?}");
            return eprintln!("OP bar - cylinder: refused {}", &s[..s.len().min(900)]);
        }
    };
    let by = geom_core::test_support::rigid(&(turned(75.0) * axes(y, x, -z)), tol);
    let thorn: Fin = match crate::transform_rigid(&two, &by) {
        Ok(b) => b.finished("the two thorns moved", tol),
        Err(e) => return eprintln!("OP thorns not moved {e:?}"),
    };
    let low_arm = brick([-1.0, -3.5, -0.5], [-0.6, 0.2, -0.2], id).finished("arm", tol);
    let high_arm = brick([-1.0, -7.5, 0.2], [-0.6, 0.2, 0.5], up).finished("arm", tol);
    let slab = brick([-2.0, -5.0, -6.0], [2.0, -3.0, 8.0], id).finished("slab", tol);
    let beam = brick([-0.13, 1.3, -0.61], [0.57, 5.0, 0.13], turned(75.0)).finished("beam", tol);
    let foot = brick([-0.21, -4.5, -5.3], [0.24, 1.9, -4.6], id).finished("foot", tol);
    // The direct unions.
    let posts = join("low + high", &low, &high);
    if let Some(p) = &posts {
        join("posts + thorn", p, &thorn);
    }
    join("low + thorn", &low, &thorn);
    // One solid by its bridges, the touch made last or first.
    let a = join("low + arm", &low, &low_arm).and_then(|a| join("low arm + slab", &a, &slab));
    let b = join("high + arm", &high, &high_arm);
    let t = join("thorn + beam", &thorn, &beam).and_then(|t| join("thorn beam + foot", &t, &foot));
    let (Some(a), Some(b), Some(t)) = (a, b, t) else {
        return;
    };
    if let Some(u) = join("U of posts", &a, &b) {
        join("U + thorn", &u, &t);
    }
    if let Some(u) = join("low U + thorn", &a, &t) {
        join("that + high", &u, &b);
    }
}

/// [`lone_thorn`] with each edge described on its two faces.
fn resting_thorn(c: Point3<f64>) -> Body<f64> {
    let tol = Tol::witness();
    let mut body = lone_thorn(c);
    let all: Vec<EdgeKey> = body.edges.keys().collect();
    for e in all {
        let held = body.curves[body.edges[e].curve].certified().unwrap();
        let (carrier, (t0, t1)) = (held.carrier().clone(), held.params());
        let (h0, h1) = (body.edges[e].he_plus, body.edges[e].he_minus);
        let on = |h: crate::HalfEdgeKey| {
            body.get_face(body.face_of_half_edge(h).unwrap())
                .unwrap()
                .surface
        };
        let spec = geom_brep::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::Intersection {
                pair: geom_brep::SurfacePair::new(on(h0), on(h1)),
                selector: geom_brep::CurveSelector::Witness(carrier.eval(0.5 * (t0 + t1))),
            },
            carrier,
            param_start: t0,
            param_end: t1,
        };
        body.set_edge_curve(e, spec, tol).unwrap();
    }
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    body
}
