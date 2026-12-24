//! Review probe (r2) of PR 10418: plane cuts of a cone parallel to its
//! axis (and to a generator) at poses the PR's rows do not try, each
//! volume against a slice quadrature that reads no conic, and the three
//! ops against one another.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::approx::band;
use crate::revolve_common::{axis_y, validated};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::{brick, finished};
use sweep::{Revolution, revolve};
use topo::{AtRestBody, BooleanError, BooleanOp};

/// A frustum about `+y`: radius `r0` at `y = 0`, `r1` at `y = h`, times `s`.
#[derive(Clone, Copy, Debug)]
struct Frustum {
    r0: f64,
    r1: f64,
    h: f64,
}
impl Frustum {
    fn r(&self, y: f64) -> f64 {
        if y < 0.0 || y > self.h {
            0.0
        } else {
            self.r0 + (self.r1 - self.r0) * y / self.h
        }
    }
    fn volume(&self) -> f64 {
        std::f64::consts::PI * self.h / 3.0 * (self.r0 * self.r0 + self.r0 * self.r1 + self.r1 * self.r1)
    }
    fn body(&self, s: f64) -> AtRestBody<f64> {
        let tol = Tol::witness();
        let mut pts = vec![(0.0, 0.0), (self.r0, 0.0)];
        if self.r1 > 0.0 {
            pts.push((self.r1, self.h));
        }
        pts.push((0.0, self.h));
        let lp = ProfileLoop::polygon(pts.into_iter().map(|(x, y)| Point2::new(x * s, y * s)));
        revolve(&validated(vec![lp]), axis_y(), Revolution::Full, tol).unwrap().body
    }
}

/// An axis-parallel box in the frustum's frame, turned by `turn` about the axis.
#[derive(Clone, Copy, Debug)]
struct Box3 {
    x: (f64, f64),
    y: (f64, f64),
    z: (f64, f64),
}

/// area of disc(r) ∩ [x0,x1]×[z0,z1], by θ-substituted midpoint quadrature.
fn disc_rect(r: f64, x: (f64, f64), z: (f64, f64)) -> f64 {
    if r <= 0.0 {
        return 0.0;
    }
    let (a, b) = (x.0.max(-r), x.1.min(r));
    if a >= b {
        return 0.0;
    }
    let (ta, tb) = ((a / r).asin(), (b / r).asin());
    let n = 3000;
    let dt = (tb - ta) / f64::from(n);
    let mut sum = 0.0;
    for i in 0..n {
        let t = ta + (f64::from(i) + 0.5) * dt;
        let w = r * t.cos();
        let len = (z.1.min(w) - z.0.max(-w)).max(0.0);
        sum += len * r * t.cos() * dt;
    }
    sum
}

/// vol(frustum ∩ box), slices in y (Simpson, split at the box's and frustum's ends).
fn overlap(f: &Frustum, b: &Box3) -> f64 {
    let (y0, y1) = (b.y.0.max(0.0), b.y.1.min(f.h));
    if y0 >= y1 {
        return 0.0;
    }
    let n = 600;
    let hstep = (y1 - y0) / f64::from(n);
    let g = |y: f64| disc_rect(f.r(y.clamp(0.0, f.h)).max(0.0), b.x, b.z);
    let mut sum = g(y0) + g(y1);
    for i in 1..n {
        sum += g(y0 + f64::from(i) * hstep) * if i % 2 == 1 { 4.0 } else { 2.0 };
    }
    sum * hstep / 3.0
}

fn op_of(op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>, tol: Tol) -> Result<topo::BooleanResult<f64>, BooleanError> {
    match op {
        BooleanOp::Union => topo::union(a, b, tol),
        BooleanOp::Intersect => topo::intersect(a, b, tol),
        BooleanOp::Subtract => topo::subtract(a, b, tol),
    }
}

/// (volume, pad) of a result, or a short refusal; validity flags appended.
fn measured(label: &str, r: &Result<topo::BooleanResult<f64>, BooleanError>, tol: Tol) -> Option<(f64, f64)> {
    match r {
        Err(e) => {
            let s = format!("{e}");
            let d = format!("{e:?}");
            println!("[r2] {label}: REFUSED {} || {}", &d.chars().take(90).collect::<String>(), s.chars().take(160).collect::<String>());
            None
        }
        Ok(r) => match r.body() {
            None => {
                println!("[r2] {label}: EMPTY");
                Some((0.0, 0.0))
            }
            Some(bb) => {
                let t2 = topo::validate_closed(&bb.body).is_ok();
                let t3r = topo::validate_pseudomanifold(&bb.body, bb.contacts(), tol);
                if let Err(e) = &t3r {
                    println!("[r2] {label}: T3 {}", format!("{e:?}").chars().take(700).collect::<String>());
                }
                let t3 = t3r.is_ok();
                let cert = topo::validate_geometric_certificate(&bb.body, tol).is_ok();
                let geo = topo::validate_geometric(&bb.body, tol);
                if !(t2 && t3 && cert && geo.is_ok()) {
                    println!("[r2] {label}: INVALID t2 {t2} t3 {t3} cert {cert} geo {:?}", geo.err().map(|e| format!("{e:?}").chars().take(200).collect::<String>()));
                }
                match topo::mass_properties(&bb.body, tol, topo::test_support::pinned_resolution(tol)) {
                    Ok(m) => Some((m.enclosure.volume, m.enclosure.volume_pad)),
                    Err(e) => {
                        println!("[r2] {label}: MASS REFUSED {e:?}");
                        None
                    }
                }
            }
        },
    }
}

struct Case {
    name: String,
    f: Frustum,
    b: Box3,
    /// turn of the box about the cone's axis
    turn: f64,
    /// the common pose and scale
    pose: Affine3<f64>,
    s: f64,
    /// the box turned by this about the `z` line through `(x.0, 0, 0)`, after which
    /// it is read as the half-space past its face `x = x.0` (the reference then is
    /// the chord formula)
    tilt: f64,
}

/// The area of the disc of radius `r` past the chord `d` from its centre.
fn past_chord(r: f64, d: f64) -> f64 {
    if r <= 0.0 || d >= r {
        return 0.0;
    }
    if d <= -r {
        return std::f64::consts::PI * r * r;
    }
    r * r * (d / r).acos() - d * (r * r - d * d).sqrt()
}

/// vol(frustum ∩ {x ≥ d0 − y·tan τ}), Simpson over the slices.
fn overlap_tilted(f: &Frustum, d0: f64, tilt: f64) -> f64 {
    let n = 20000;
    let hs = f.h / f64::from(n);
    let g = |y: f64| past_chord(f.r(y.clamp(0.0, f.h)), d0 - y * tilt.tan());
    let mut sum = g(0.0) + g(f.h);
    for i in 1..n {
        sum += g(f64::from(i) * hs) * if i % 2 == 1 { 4.0 } else { 2.0 };
    }
    sum * hs / 3.0
}

fn generic_pose() -> Affine3<f64> {
    Affine3::translation(Vec3::new(0.37, -1.21, 2.9))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.3, -0.5, 0.81).normalize(), 0.7731)
}

fn operands(c: &Case) -> (AtRestBody<f64>, AtRestBody<f64>) {
    let tol = Tol::witness();
    let s = c.s;
    let place = |raw: &topo::Body<f64>, m: Affine3<f64>, what: &str| {
        finished(what, topo::transform_rigid(raw, &geom_core::test_support::rigid(&m, tol)).unwrap(), tol)
    };
    let cone = place(&c.f.body(s), c.pose, "the cone");
    let raw = brick::<f64>((c.b.x.0 * s, c.b.x.1 * s), (c.b.y.0 * s, c.b.y.1 * s), (c.b.z.0 * s, c.b.z.1 * s), tol);
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), c.turn);
    let pivot = Point3::new(c.b.x.0 * s, 0.0, 0.0);
    let tilt = Affine3::rotation_about_axis(pivot, Vec3::new(0.0, 0.0, 1.0), c.tilt);
    let other = place(&raw, c.pose * turn * tilt, "the box");
    (cone, other)
}

/// Runs all six ops; returns whether everything that built was right.
fn run(c: &Case) -> bool {
    let tol = Tol::witness();
    let (cone, other) = operands(c);
    let s3 = c.s.powi(3);
    let va = c.f.volume() * s3;
    let vb = (c.b.x.1 - c.b.x.0) * (c.b.y.1 - c.b.y.0) * (c.b.z.1 - c.b.z.0) * s3;
    let vab = if c.tilt == 0.0 { overlap(&c.f, &c.b) } else { overlap_tilted(&c.f, c.b.x.0, c.tilt) } * s3;
    let mut ok = true;
    let mut got = vec![];
    for (op, cone_first, want) in [
        (BooleanOp::Intersect, true, vab),
        (BooleanOp::Intersect, false, vab),
        (BooleanOp::Union, true, va + vb - vab),
        (BooleanOp::Union, false, va + vb - vab),
        (BooleanOp::Subtract, true, va - vab),
        (BooleanOp::Subtract, false, vb - vab),
    ] {
        let (a, b) = if cone_first { (&cone, &other) } else { (&other, &cone) };
        let label = format!("{} {op:?} cone_first {cone_first}", c.name);
        let t0 = std::time::Instant::now();
        let r = op_of(op, a, b, tol);
        let m = measured(&label, &r, tol);
        if let Some((v, pad)) = m {
            // the quadrature is good to about 1e-6 of the overlap
            let slack = pad + 1e-5 * vab.abs() + 3e-8 * s3 + 1e-12 * want.abs();
            let good = (v - want).abs() <= slack;
            println!(
                "[r2] {label}: {} v {v:.9e} ± {pad:.1e} want {want:.9e} diff {:.2e} ({:.1}s)",
                if good { "OK" } else { "WRONG" },
                v - want,
                t0.elapsed().as_secs_f64()
            );
            ok &= good;
        }
        got.push(m);
    }
    // the three together: vol(A) + vol(B) = vol(U) + vol(I), by the kernel's own measure
    if let (Some((i, ip)), Some((u, up))) = (got[0], got[2]) {
        let gap = va + vb - u - i;
        let good = gap.abs() <= ip + up + 1e-12 * (va + vb);
        println!("[r2] {} SUM {} gap {gap:.2e} pads {:.1e}", c.name, if good { "OK" } else { "WRONG" }, ip + up);
        ok &= good;
    }
    if let (Some((i, ip)), Some((d, dp))) = (got[0], got[4]) {
        let gap = va - d - i;
        let good = gap.abs() <= ip + dp + 1e-12 * va;
        println!("[r2] {} DIFF {} gap {gap:.2e}", c.name, if good { "OK" } else { "WRONG" });
        ok &= good;
    }
    ok
}

fn apex_cone(alpha_deg: f64) -> Frustum {
    Frustum { r0: 1.0, r1: 0.0, h: 1.0 / alpha_deg.to_radians().tan() }
}

fn half_space(d: f64, f: &Frustum) -> Box3 {
    Box3 { x: (d, 3.0), y: (-0.5, f.h + 0.5), z: (-3.0, 3.0) }
}

macro_rules! row {
    ($name:ident, $case:expr) => {
        #[test]
        fn $name() {
            let c: Case = $case;
            let ok = run(&c);
            println!("[r2] {} VERDICT {}", c.name, if ok { "clean" } else { "DEFECT" });
            assert!(ok, "{}", c.name);
        }
    };
}

fn case(name: &str, f: Frustum, b: Box3, turn: f64, pose: Affine3<f64>, s: f64) -> Case {
    Case { name: name.into(), f, b, turn, pose, s, tilt: 0.0 }
}

/// The cone of half-angle 30° against a half-space whose face stands `off` from
/// parallel to the generator it faces: a parabola at 0, a hyperbola at `off < 0`
/// (steeper, towards the axis' direction), an ellipse's arc at `off > 0`.
fn near_generator(name: &str, off: f64) -> Case {
    let f = apex_cone(30.0);
    // the generator on the +x side is x = 1 − y·tan 30°, so the plane x = d0 − y·tan τ
    // is parallel to it at τ = 30°.
    let b = Box3 { x: (0.3, 6.3), y: (-3.0, 5.0), z: (-3.0, 3.0) };
    Case { name: name.into(), f, b, turn: 0.4, pose: generic_pose(), s: 1.0, tilt: 30.0_f64.to_radians() + off }
}
row!(r2_gen_parabola, near_generator("generator exact", 0.0));
row!(r2_gen_in_band_plus, near_generator("generator +2e-10", 2e-10));
row!(r2_gen_in_band_minus, near_generator("generator -2e-10", -2e-10));
row!(r2_gen_hyper_1e6, near_generator("generator -1e-6", -1e-6));
row!(r2_gen_ellipse_1e6, near_generator("generator +1e-6", 1e-6));
row!(r2_gen_hyper_1e3, near_generator("generator -1e-3", -1e-3));
row!(r2_gen_hyper_1e8, near_generator("generator -1e-8", -1e-8));
row!(r2_gen_ellipse_1e8, near_generator("generator +1e-8", 1e-8));

/// Claim 7: a built body is used.
#[test]
fn r2_a_built_body_is_used() {
    let tol = Tol::witness();
    let f = apex_cone(30.0);
    let c = case("usable", f, half_space(0.3, &f), 0.4, generic_pose(), 1.0);
    let (cone, other) = operands(&c);
    let vab = overlap(&c.f, &c.b);
    for (op, want) in [(BooleanOp::Intersect, vab), (BooleanOp::Subtract, f.volume() - vab)] {
        let r = op_of(op, &cone, &other, tol).unwrap_or_else(|e| panic!("{op:?}: {e:?}"));
        let body = r.body().expect("a body").body.clone();
        let (v0, p0) = {
            let m = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol)).unwrap().enclosure;
            (m.volume, m.volume_pad)
        };
        println!("[r2] usable {op:?}: volume {v0:.9} ± {p0:.1e} want {want:.9}");
        // tessellate
        match mesh::tessellate(&body, 2e-3, tol) {
            Ok(m) => println!("[r2] usable {op:?}: mesh {:?}", mesh::validate::check_mesh(&m).map_err(|e| format!("{e:?}").chars().take(200).collect::<String>())),
            Err(e) => println!("[r2] usable {op:?}: MESH REFUSED {}", format!("{e:?}").chars().take(300).collect::<String>()),
        }
        // STEP
        match step_export::step_string(&body, &step_export::StepOptions::default(), tol) {
            Ok(text) => {
                std::fs::create_dir_all("/home/user/r2-step").unwrap();
                std::fs::write(format!("/home/user/r2-step/{op:?}.step"), &text).unwrap();
                println!("[r2] usable {op:?}: STEP {} bytes, volume {v0:.12}", text.len());
            }
            Err(e) => println!("[r2] usable {op:?}: STEP REFUSED {}", format!("{e:?}").chars().take(300).collect::<String>()),
        }
        // move
        let g = Affine3::translation(Vec3::new(-3.0, 0.5, 0.25))
            * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.6, 0.0, 0.8), 2.1);
        match topo::transform_rigid(&body, &geom_core::test_support::rigid(&g, tol)) {
            Ok(moved) => {
                let geo = topo::validate_geometric(&moved, tol).map_err(|e| format!("{e:?}").chars().take(200).collect::<String>());
                let m = topo::mass_properties(&finished("moved", moved, tol), tol, topo::test_support::pinned_resolution(tol)).map(|m| m.enclosure.volume);
                println!("[r2] usable {op:?}: moved geo {geo:?} volume {m:?}");
            }
            Err(e) => println!("[r2] usable {op:?}: MOVE REFUSED {}", format!("{e:?}").chars().take(300).collect::<String>()),
        }
        // cut again: a second box across the first cut's hyperbola edge, in the same frame
        let b2 = Box3 { x: (-3.0, 3.0), y: (0.2, 0.6), z: (-0.1, 3.0) };
        let c2 = case("second", f, b2, 0.4, generic_pose(), 1.0);
        let (_, second) = operands(&c2);
        let both = Box3 { x: (0.3, 3.0), y: (0.2, 0.6), z: (-0.1, 3.0) };
        let v2 = overlap(&f, &b2);
        let v12 = overlap(&f, &both);
        // (cone ∩ H) ∩ B2 = v12 ; (cone ∖ H) ∩ B2 = v2 − v12 ; minus: v − that
        let inner = if op == BooleanOp::Intersect { v12 } else { v2 - v12 };
        for (op2, want2) in [(BooleanOp::Intersect, inner), (BooleanOp::Subtract, want - inner), (BooleanOp::Union, want + 6.0 * 0.4 * 3.1 - inner)] {
            let r2 = op_of(op2, &body, &second, tol);
            let label = format!("usable {op:?} then {op2:?}");
            if let Some((v, pad)) = measured(&label, &r2, tol) {
                let good = (v - want2).abs() <= pad + 3e-6;
                println!("[r2] {label}: {} v {v:.9} ± {pad:.1e} want {want2:.9} diff {:.2e}", if good { "OK" } else { "WRONG" }, v - want2);
            }
        }
    }
}

// Half-angles from 1° to 85°, the cut 0.3 off the axis, generic pose.
row!(r2_alpha_01, { let f = apex_cone(1.0); case("alpha 1", f, Box3 { x: (0.3, 3.0), y: (-0.5, f.h + 0.5), z: (-3.0, 3.0) }, 0.4, generic_pose(), 1.0) });
row!(r2_alpha_05, { let f = apex_cone(5.0); case("alpha 5", f, half_space(0.3, &f), 0.4, generic_pose(), 1.0) });
row!(r2_alpha_20, { let f = apex_cone(20.0); case("alpha 20", f, half_space(0.3, &f), 0.4, generic_pose(), 1.0) });
row!(r2_alpha_45, { let f = apex_cone(45.0); case("alpha 45", f, half_space(0.3, &f), 0.4, generic_pose(), 1.0) });
row!(r2_alpha_70, { let f = apex_cone(70.0); case("alpha 70", f, half_space(0.3, &f), 0.4, generic_pose(), 1.0) });
row!(r2_alpha_85, { let f = apex_cone(85.0); case("alpha 85", f, half_space(0.3, &f), 0.4, generic_pose(), 1.0) });
// A frustum, the cut leaving through both rims and through one.
row!(r2_frustum_both_rims, { let f = Frustum { r0: 1.0, r1: 0.4, h: 0.8 }; case("frustum both rims", f, half_space(0.25, &f), 1.1, generic_pose(), 1.0) });
row!(r2_frustum_one_rim, { let f = Frustum { r0: 1.0, r1: 0.4, h: 0.8 }; case("frustum one rim", f, half_space(0.6, &f), 1.1, generic_pose(), 1.0) });
// narrowing upward vs widening upward (the other nappe direction along +y)
row!(r2_frustum_widening, { let f = Frustum { r0: 0.3, r1: 1.0, h: 0.9 }; case("frustum widening", f, half_space(0.5, &f), 2.3, generic_pose(), 1.0) });
// A box corner edge through the conic's vertex: the edge x = d, z = 0 runs along the axis through it.
row!(r2_corner_edge_through_vertex, { let f = apex_cone(45.0); case("edge through vertex", f, Box3 { x: (0.3, 3.0), y: (-0.5, 2.0), z: (0.0, 3.0) }, 0.0, generic_pose(), 1.0) });
// A box corner on the conic's vertex: (d, y_v, 0), y_v = 1 − d.
row!(r2_corner_on_vertex, { let f = apex_cone(45.0); case("corner on vertex", f, Box3 { x: (0.3, 3.0), y: (-0.5, 0.7), z: (0.0, 3.0) }, 0.0, generic_pose(), 1.0) });
// The box top face through the vertex height: its edge x = d, y = y_v is tangent to the cone at the vertex.
row!(r2_top_face_at_vertex_height, { let f = apex_cone(45.0); case("top at vertex height", f, Box3 { x: (0.3, 3.0), y: (-0.5, 0.7), z: (-3.0, 3.0) }, 0.0, generic_pose(), 1.0) });
// A bar through both walls: two axis-parallel faces each side, x in [-0.2, 0.25].
row!(r2_slab_two_cuts, { let f = apex_cone(30.0); case("slab two cuts", f, Box3 { x: (-0.2, 0.25), y: (-0.5, 3.0), z: (-3.0, 3.0) }, 0.9, generic_pose(), 1.0) });
// A square bar along the axis off-centre: four hyperbolas meeting pairwise at the bar's edges.
row!(r2_square_bar_four_cuts, { let f = apex_cone(30.0); case("square bar", f, Box3 { x: (0.1, 0.5), y: (-0.5, 3.0), z: (-0.3, 0.2) }, 0.9, generic_pose(), 1.0) });
// A square bar holding the axis: four hyperbola arcs ringing the apex.
row!(r2_square_bar_about_axis, { let f = apex_cone(30.0); case("square bar about axis", f, Box3 { x: (-0.2, 0.3), y: (-0.5, 3.0), z: (-0.25, 0.15) }, 0.9, generic_pose(), 1.0) });
// A pocket: the box ends inside the cone (its bottom face a circle cut), clear of the base.
row!(r2_pocket, { let f = apex_cone(30.0); case("pocket", f, Box3 { x: (0.2, 3.0), y: (0.4, 3.0), z: (-0.3, 0.35) }, 0.9, generic_pose(), 1.0) });
// Scales and places.
row!(r2_scale_tenth_mm, { let f = apex_cone(30.0); case("0.1 mm scale", f, half_space(0.3, &f), 0.4, Affine3::identity(), 1e-4) });
row!(r2_scale_tenth_mm_posed, { let f = apex_cone(30.0); let g = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.3, -0.5, 0.81).normalize(), 0.7731); case("0.1 mm scale posed", f, half_space(0.3, &f), 0.4, g, 1e-4) });
row!(r2_far_from_origin, { let f = apex_cone(30.0); let g = Affine3::translation(Vec3::new(300.0, -200.0, 150.0)) * generic_pose(); case("far", f, half_space(0.3, &f), 0.4, g, 1.0) });
row!(r2_scale_100m, { let f = apex_cone(30.0); case("100 m scale", f, half_space(0.3, &f), 0.4, generic_pose(), 100.0) });
// near the axis at a generic pose
row!(r2_near_axis_1e3, { let f = apex_cone(45.0); case("near axis 1e-3", f, half_space(1e-3, &f), 0.4, generic_pose(), 1.0) });
row!(r2_near_axis_1e5, { let f = apex_cone(45.0); case("near axis 1e-5", f, half_space(1e-5, &f), 0.4, generic_pose(), 1.0) });
// near the base rim: the cut takes a sliver
row!(r2_sliver_at_rim, { let f = apex_cone(45.0); case("sliver at rim", f, half_space(0.999, &f), 0.4, generic_pose(), 1.0) });

/// The reference's own check: the half-space overlap against the PR's
/// closed form for the unit cone, `d = 0.3`.
#[test]
fn r2_the_quadrature_reads_the_closed_form() {
    let f = apex_cone(45.0);
    for d in [0.3, 1e-2, 0.9] {
        let d: f64 = d;
        let whole = std::f64::consts::FRAC_PI_3;
        let chord = d * (1.0 - d * d).sqrt();
        let past = whole / 2.0 - (chord + d.asin()) / 2.0 + d.powi(3) / 3.0 * (1.0 / d).acosh() + (d.asin() - chord) / 6.0;
        let q = overlap(&f, &half_space(d, &f));
        println!("[r2] quadrature d {d}: {q:.10} against {past:.10} rel {:.1e}", (q - past) / past);
        assert!((q - past).abs() < 2e-6 * past);
    }
    let _ = band();
}

// The PR's own near-axis fixture (identity pose), tier 3' asked.
row!(r2_near_axis_identity_1e2, { let f = apex_cone(45.0); case("near axis identity 1e-2", f, Box3 { x: (1e-2, 2.0), y: (-0.5, 1.5), z: (-2.0, 2.0) }, 0.0, Affine3::identity(), 1.0) });
row!(r2_near_axis_identity_1e4, { let f = apex_cone(45.0); case("near axis identity 1e-4", f, Box3 { x: (1e-4, 2.0), y: (-0.5, 1.5), z: (-2.0, 2.0) }, 0.0, Affine3::identity(), 1.0) });
row!(r2_near_axis_generic_3e2, { let f = apex_cone(45.0); case("near axis 3e-2", f, half_space(3e-2, &f), 0.4, generic_pose(), 1.0) });
row!(r2_near_axis_generic_1e1, { let f = apex_cone(45.0); case("near axis 1e-1", f, half_space(1e-1, &f), 0.4, generic_pose(), 1.0) });
row!(r2_near_axis_tenth_mm_scale, { let f = apex_cone(45.0); case("near axis 1e-2 at 0.1 mm", f, half_space(1e-2, &f), 0.4, generic_pose(), 1e-4) });
// A box over the apex, its floor inside the cone: four hyperbolas ring the apex on the cone face.
row!(r2_box_over_the_apex, { let f = apex_cone(30.0); case("box over the apex", f, Box3 { x: (-0.2, 0.3), y: (1.0, 3.0), z: (-0.25, 0.15) }, 0.9, generic_pose(), 1.0) });
row!(r2_box_over_the_apex_identity, { let f = apex_cone(30.0); case("box over the apex identity", f, Box3 { x: (-0.2, 0.3), y: (1.0, 3.0), z: (-0.25, 0.15) }, 0.0, Affine3::identity(), 1.0) });
// A box through the wall (three hyperbolas and a circle ring one piece of the cone face), at eight turns about the axis: over the seam somewhere.
macro_rules! bite {
    ($name:ident, $turn:expr) => {
        row!($name, { let f = apex_cone(45.0); case(concat!("bite turn ", stringify!($turn)), f, Box3 { x: (0.45, 2.0), y: (0.25, 0.9), z: (-0.2, 0.15) }, $turn, generic_pose(), 1.0) });
    };
}
bite!(r2_bite_0, 0.0);
bite!(r2_bite_1, 0.785);
bite!(r2_bite_2, 1.5707963267948966);
bite!(r2_bite_3, 2.4);
bite!(r2_bite_4, 3.141592653589793);
bite!(r2_bite_5, 3.9);
bite!(r2_bite_6, 4.71238898038469);
bite!(r2_bite_7, 5.6);
// identity pose, the box's faces on the axis planes of the seam
row!(r2_bite_identity_0, { let f = apex_cone(45.0); case("bite identity 0", f, Box3 { x: (0.45, 2.0), y: (0.25, 0.9), z: (-0.2, 0.15) }, 0.0, Affine3::identity(), 1.0) });
row!(r2_bite_identity_pi, { let f = apex_cone(45.0); case("bite identity pi", f, Box3 { x: (0.45, 2.0), y: (0.25, 0.9), z: (-0.2, 0.15) }, std::f64::consts::PI, Affine3::identity(), 1.0) });
row!(r2_bite_identity_half_pi, { let f = apex_cone(45.0); case("bite identity pi/2", f, Box3 { x: (0.45, 2.0), y: (0.25, 0.9), z: (-0.2, 0.15) }, std::f64::consts::FRAC_PI_2, Affine3::identity(), 1.0) });
row!(r2_bite_identity_neg_half_pi, { let f = apex_cone(45.0); case("bite identity -pi/2", f, Box3 { x: (0.45, 2.0), y: (0.25, 0.9), z: (-0.2, 0.15) }, -std::f64::consts::FRAC_PI_2, Affine3::identity(), 1.0) });

/// Several rings on one cone face: the cone less one bite, then less another,
/// then a third between them; each leaves a ring-bounded pocket in the wall.
#[test]
fn r2_several_rings_on_one_face() {
    let tol = Tol::witness();
    let f = apex_cone(45.0);
    let bite = Box3 { x: (0.45, 2.0), y: (0.25, 0.9), z: (-0.2, 0.15) };
    let one = overlap(&f, &bite);
    let mut body = operands(&case("rings", f, bite, 0.0, generic_pose(), 1.0)).0;
    let mut want = f.volume();
    for (k, turn) in [0.3_f64, 2.5, 4.4, 1.4, 5.5].into_iter().enumerate() {
        let (_, tool) = operands(&case("rings", f, bite, turn, generic_pose(), 1.0));
        let label = format!("rings: less bite {k} at {turn}");
        let r = op_of(BooleanOp::Subtract, &body, &tool, tol);
        want -= one;
        match measured(&label, &r, tol) {
            Some((v, pad)) => {
                let good = (v - want).abs() <= pad + 1e-5 * one * (k as f64 + 1.0);
                println!("[r2] {label}: {} v {v:.9} ± {pad:.1e} want {want:.9} diff {:.2e}", if good { "OK" } else { "WRONG" }, v - want);
                body = r.unwrap().body().unwrap().body.clone();
            }
            None => return,
        }
    }
    // and the last body against a half-space across two of the pockets
    let hs = Box3 { x: (0.1, 3.0), y: (-0.5, 2.0), z: (-3.0, 3.0) };
    let (_, tool) = operands(&case("rings", f, hs, 0.9, generic_pose(), 1.0));
    for op in [BooleanOp::Intersect, BooleanOp::Subtract] {
        let r = op_of(op, &body, &tool, tol);
        if let Some((v, pad)) = measured(&format!("rings: then {op:?} a half-space"), &r, tol) {
            println!("[r2] rings: then {op:?} a half-space: v {v:.9} ± {pad:.1e}");
        }
    }
}

/// Claim 7 on a near-axis body, which tier 3′ does not read: what do the later doors do?
#[test]
fn r2_a_near_axis_body_is_used() {
    let tol = Tol::witness();
    let f = apex_cone(45.0);
    for d in [1e-2, 0.1] {
        let c = case("near-axis usable", f, Box3 { x: (d, 2.0), y: (-0.5, 1.5), z: (-2.0, 2.0) }, 0.0, Affine3::identity(), 1.0);
        let (cone, other) = operands(&c);
        let r = op_of(BooleanOp::Subtract, &cone, &other, tol).unwrap_or_else(|e| panic!("{e:?}"));
        let bb = r.body().expect("a body");
        let body = bb.body.clone();
        match topo::validate_pseudomanifold(&body, bb.contacts(), tol) {
            Ok(_) => println!("[r2] near-axis usable d {d}: tier 3' passes"),
            Err(es) => {
                println!("[r2] near-axis usable d {d}: tier 3' fails with {} findings; first: {}", es.len(), es[0]);
                for e in &es {
                    println!("[r2]   finding: {}", format!("{e:?}").chars().take(160).collect::<String>());
                }
            }
        }
        // which edges are those? print each edge's curve kind and ends
        for (k, e) in body.edges() {
            let s = format!("{:?}", e);
            println!("[r2]   edge {k:?}: {}", s.chars().take(140).collect::<String>());
        }
        match mesh::tessellate(&body, 2e-3, tol) {
            Ok(m) => println!("[r2] near-axis usable d {d}: mesh {:?}", mesh::validate::check_mesh(&m).map_err(|e| format!("{e:?}").chars().take(200).collect::<String>())),
            Err(e) => println!("[r2] near-axis usable d {d}: MESH REFUSED {}", format!("{e:?}").chars().take(300).collect::<String>()),
        }
        match step_export::step_string(&body, &step_export::StepOptions::default(), tol) {
            Ok(text) => {
                std::fs::create_dir_all("/home/user/r2-step").unwrap();
                std::fs::write(format!("/home/user/r2-step/near_axis_{d}.step"), &text).unwrap();
                println!("[r2] near-axis usable d {d}: STEP {} bytes", text.len());
            }
            Err(e) => println!("[r2] near-axis usable d {d}: STEP REFUSED {}", format!("{e:?}").chars().take(300).collect::<String>()),
        }
        // cut again across the hyperbola edge
        let b2 = Box3 { x: (-0.3, 0.3), y: (0.2, 0.5), z: (-3.0, 3.0) };
        let (_, second) = operands(&case("second", f, b2, 0.0, Affine3::identity(), 1.0));
        let both = Box3 { x: (-0.3, d), y: (0.2, 0.5), z: (-3.0, 3.0) };
        let inner = overlap(&f, &both);
        let whole = f.volume() - overlap(&f, &c.b);
        for (op2, want2) in [(BooleanOp::Intersect, inner), (BooleanOp::Subtract, whole - inner)] {
            let r2 = op_of(op2, &body, &second, tol);
            let label = format!("near-axis usable d {d} then {op2:?}");
            if let Some((v, pad)) = measured(&label, &r2, tol) {
                let good = (v - want2).abs() <= pad + 3e-6;
                println!("[r2] {label}: {} v {v:.9} ± {pad:.1e} want {want2:.9} diff {:.2e}", if good { "OK" } else { "WRONG" }, v - want2);
            }
        }
    }
}

/// Subtracts `tools` from the cone in turn, each volume against the running reference.
fn chain(name: &str, f: Frustum, tools: &[(Box3, f64, f64)]) {
    let tol = Tol::witness();
    let mut body = operands(&case(name, f, tools[0].0, 0.0, generic_pose(), 1.0)).0;
    let mut want = f.volume();
    for (k, (b, turn, less)) in tools.iter().enumerate() {
        let (_, tool) = operands(&case(name, f, *b, *turn, generic_pose(), 1.0));
        let label = format!("{name}: step {k}");
        let r = op_of(BooleanOp::Subtract, &body, &tool, tol);
        want -= less;
        match measured(&label, &r, tol) {
            Some((v, pad)) => {
                let good = (v - want).abs() <= pad + 2e-5 * less.abs().max(1e-3);
                println!("[r2] {label}: {} v {v:.9} ± {pad:.1e} want {want:.9} diff {:.2e}", if good { "OK" } else { "WRONG" }, v - want);
                body = r.unwrap().body().unwrap().body.clone();
            }
            None => return,
        }
    }
}

/// A ring-bounded pocket on the wall, then a box over the apex (its run rings the apex), and the other order.
#[test]
fn r2_a_ring_and_a_run_round_the_apex() {
    let f = apex_cone(45.0);
    let bite = Box3 { x: (0.45, 2.0), y: (0.25, 0.9), z: (-0.2, 0.15) };
    let cap = Box3 { x: (-0.2, 0.3), y: (0.55, 3.0), z: (-0.25, 0.15) };
    let (vb, vc) = (overlap(&f, &bite), overlap(&f, &cap));
    chain("bite then apex box", f, &[(bite, 0.0, vb), (cap, 0.0, vc)]);
    chain("apex box then bite", f, &[(cap, 0.0, vc), (bite, 0.0, vb)]);
    chain("apex box then two bites", f, &[(cap, 0.0, vc), (bite, 0.0, vb), (bite, 2.2, vb)]);
    chain("two bites then apex box", f, &[(bite, 0.7, vb), (bite, 3.3, vb), (cap, 0.0, vc)]);
}

/// A pocket, then a larger box that holds the pocket's ring wholly in its footprint.
#[test]
fn r2_a_bite_inside_a_bigger_bite() {
    let f = apex_cone(45.0);
    let small = Box3 { x: (0.45, 2.0), y: (0.4, 0.5), z: (-0.05, 0.05) };
    let big = Box3 { x: (0.3, 2.0), y: (0.25, 0.9), z: (-0.2, 0.15) };
    let (vs, vb) = (overlap(&f, &small), overlap(&f, &big));
    // the small one lies inside the big one's bite where it is deeper? No: small's x.0 = 0.45 > 0.3, so
    // small ⊂ big, and the second step removes big ∖ small.
    chain("small then big bite", f, &[(small, 0.0, vs), (big, 0.0, vb - vs)]);
    // a pocket beside the big one, their footprints apart by a little
    let beside = Box3 { x: (0.45, 2.0), y: (0.25, 0.9), z: (0.16, 0.3) };
    let vbe = overlap(&f, &beside);
    chain("big then one beside it", f, &[(big, 0.0, vb), (beside, 0.0, vbe)]);
    // a slab cut along the axis after a pocket: the run crosses the whole wall, the ring on one side
    let slab = Box3 { x: (-3.0, 3.0), y: (-0.5, 2.0), z: (0.3, 3.0) };
    let vsl = overlap(&f, &slab);
    chain("pocket then a cut along the axis beside it", f, &[(big, 0.0, vb), (slab, 0.0, vsl)]);
    let slab2 = Box3 { x: (-3.0, 3.0), y: (-0.5, 2.0), z: (-3.0, -0.3) };
    chain("pocket then a cut along the axis on its other side", f, &[(big, 0.0, vb), (slab2, 0.0, overlap(&f, &slab2))]);
}

/// The hex nut's chamfer (the PR's fixture), turned about its axis and moved to a generic pose.
#[test]
fn r2_a_hex_nut_at_a_generic_pose() {
    use std::f64::consts::{FRAC_PI_3, FRAC_PI_6};
    let tol = Tol::witness();
    let simpson = |g: &dyn Fn(f64) -> f64, a: f64, b: f64| {
        let n = 2000;
        let h = (b - a) / f64::from(n);
        let mut s = g(a) + g(b);
        for i in 1..n {
            s += g(a + f64::from(i) * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
        }
        s * h / 3.0
    };
    for (what, pose, twist) in [
        ("generic", generic_pose(), 0.37),
        ("generic, a flat on the seam plane", generic_pose(), 0.0),
        ("tenth turn", Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.0, 0.0), 0.3), FRAC_PI_6),
    ] {
        let place = |raw: &topo::Body<f64>, m: Affine3<f64>, name: &str| {
            finished(name, topo::transform_rigid(raw, &geom_core::test_support::rigid(&m, tol)).unwrap(), tol)
        };
        let blank = {
            let lp = ProfileLoop::polygon(
                [(0.0, 0.0), (1.35, 0.0), (1.35, 0.6), (0.95, 1.0), (0.0, 1.0)].map(|(x, y)| Point2::new(x, y)),
            );
            let body = revolve(&validated(vec![lp]), axis_y(), Revolution::Full, tol).unwrap().body;
            place(&body, pose, "the blank")
        };
        let hex = {
            let corner = 1.0 / FRAC_PI_6.cos();
            let lp = ProfileLoop::polygon((0..6).map(|k| {
                let (s, c) = (FRAC_PI_3 * f64::from(k)).sin_cos();
                Point2::new(corner * c, corner * s)
            }));
            let raw = sweep::test_support::extruded(profile::SketchPlane::xy(), vec![lp], 3.0, tol);
            let up = Affine3::translation(Vec3::new(0.0, -1.0, 0.0))
                * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.0, 0.0), -std::f64::consts::FRAC_PI_2);
            let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), twist);
            place(&raw, pose * turn * up, "the prism")
        };
        let hexagon = 12.0 * FRAC_PI_6.tan() / 2.0;
        let drop = 12.0
            * simpson(
                &|t| {
                    let r = 1.0 / t.cos();
                    let f = |r: f64| r.powi(3) / 3.0 - 0.95 * r * r / 2.0;
                    f(r) - f(0.95)
                },
                0.0,
                FRAC_PI_6,
            );
        let vc = std::f64::consts::PI * (0.6 * 1.35 * 1.35 + 0.4 / 3.0 * (1.35 * 1.35 + 1.35 * 0.95 + 0.95 * 0.95));
        let (vh, vab) = (3.0 * hexagon, hexagon - drop);
        for (op, first, want) in [
            (BooleanOp::Intersect, true, vab),
            (BooleanOp::Union, true, vc + vh - vab),
            (BooleanOp::Subtract, true, vc - vab),
            (BooleanOp::Subtract, false, vh - vab),
        ] {
            let (a, b) = if first { (&blank, &hex) } else { (&hex, &blank) };
            let label = format!("hex nut {what} {op:?} blank first {first}");
            let r = op_of(op, a, b, tol);
            if let Some((v, pad)) = measured(&label, &r, tol) {
                let good = (v - want).abs() <= pad + 1e-9 * want;
                println!("[r2] {label}: {} v {v:.9} ± {pad:.1e} want {want:.9} diff {:.2e}", if good { "OK" } else { "WRONG" }, v - want);
            }
        }
    }
}
