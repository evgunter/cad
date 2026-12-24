//! What each consumer says of a finished body carrying a spline band.
use crate::proxy::{Join, Proxy, Said, Slot, finish, proxy, short};
use crate::witness::{cyl_cyl, dump, tol};
use geom_core::{Point3, RigidMotion, Vec3};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Instant;
use topo::{AtRestBody, Body, EdgeKey};

pub fn say<R>(what: &str, f: impl FnOnce() -> Result<R, String>) -> Option<R> {
    let t = Instant::now();
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(r)) => {
            println!("  {what}: SERVES in {:?}", t.elapsed());
            Some(r)
        }
        Ok(Err(e)) => {
            println!("  {what}: REFUSES in {:?}: {e}", t.elapsed());
            None
        }
        Err(p) => {
            let m = p.downcast_ref::<String>().cloned().unwrap_or_default();
            println!("  {what}: PANICS in {:?}: {}", t.elapsed(), short(m));
            None
        }
    }
}

fn fin(b: Body<f64>) -> Result<AtRestBody<f64>, String> {
    <f64 as topo::AtRestPolicy>::finish(topo::Built::of(b), tol())
        .map_err(|e| short(e.into_findings()))
}

pub fn embedding(b: &AtRestBody<f64>) -> String {
    let band = geom_core::Band::linear(tol()).unwrap();
    let r = topo::clearance::embedded(
        &b.geometric(),
        b.faces().map(|(k, _)| k).collect(),
        band,
        topo::clearance::Budgets {
            max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        },
    );
    short(r.verdict)
}

pub fn measure(b: &AtRestBody<f64>) -> Result<(), String> {
    let m = topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol()))
        .map_err(short)?;
    let e = &m.enclosure;
    println!(
        "    volume {:e} +- {:e}, area {:e} +- {:e}",
        e.volume, e.volume_pad, e.surface_area, e.area_pad
    );
    Ok(())
}

pub fn all(b: &AtRestBody<f64>, reach: (f64, f64)) {
    // reach: (outside x of the band wall, the band's mid height)
    say("mass properties", || measure(b));
    say("embedding", || {
        let v = embedding(b);
        println!("    {v}");
        if v.starts_with("Embedded") {
            Ok(())
        } else {
            Err(v)
        }
    });
    for delta in [1e-4, 1e-5] {
        say(&format!("tessellate {delta}"), || {
            let m = mesh::tessellate(b, delta, tol()).map_err(short)?;
            mesh::validate::check_mesh(&m).map_err(|e| format!("check_mesh {e:?}"))?;
            println!(
                "    {} triangles, mesh volume {:e}",
                mesh::validate::triangle_count(&m),
                mesh::validate::signed_volume(&m)
            );
            let bounds = mesh::read_bounds(&m).map_err(short)?;
            let mut out = Vec::new();
            stl::write_binary(&bounds, &stl::BinaryOptions::default(), &mut out).map_err(short)?;
            println!("    STL {} bytes", out.len());
            Ok(())
        });
    }
    let text = say("STEP export", || {
        step_export::step_string(b, &step_export::StepOptions::default(), tol()).map_err(short)
    });
    if let Some(text) = text {
        say("STEP re-import", || {
            match step_import::import_step(&text, &step_import::ImportOptions::default(), tol())
                .map_err(short)?
            {
                step_import::StepImport::Solid { body, .. } => {
                    dump("re-imported", &body);
                    measure(&body)
                }
                other => Err(short(other)),
            }
        });
    }
    let motion = RigidMotion::rotation(
        geom_core::UnitVec3::new(
            Vec3::new(1.0, 2.0, 0.5),
            "axis",
            geom_core::Band::linear(tol()).unwrap(),
        )
        .unwrap(),
        0.7,
    )
    .and_then(|m| m.translated(Vec3::new(0.3, 0.5, -0.2)));
    say("transform and finish", || {
        let m = motion.map_err(short)?;
        fin(topo::transform_rigid(b, &m).map_err(short)?).map(|_| ())
    });
    let brick = |x: (f64, f64), y: (f64, f64), z: (f64, f64)| {
        sweep::test_support::at_rest(&sweep::test_support::brick::<f64>(x, y, z, tol()), tol())
    };
    let (x, y) = reach;
    let far = brick((1.0, 1.01), (1.0, 1.01), (1.0, 1.01));
    say("union, a far brick", || {
        topo::union(b, &far, tol()).map(|_| ()).map_err(short)
    });
    let cap = brick((-0.05, 0.05), (y + 0.015, y + 0.10), (-0.05, 0.05));
    say("subtract, a brick across the thin wall only", || {
        topo::subtract(b, &cap, tol()).map(|_| ()).map_err(short)
    });
    let through = brick((-0.05, 0.05), (y, y + 0.10), (-0.05, 0.05));
    say("subtract, a brick across the band", || {
        topo::subtract(b, &through, tol())
            .map(|_| ())
            .map_err(short)
    });
    let side = brick((x * 0.6, 0.05), (y - 0.05, y + 0.05), (-0.05, 0.05));
    say(
        "subtract, a brick along the axis across band and both walls",
        || topo::subtract(b, &side, tol()).map(|_| ()).map_err(short),
    );
    let lower = brick((-0.05, 0.05), (y * 0.8, y + 0.10), (-0.05, 0.05));
    say("subtract, a brick across the band off its middle", || {
        topo::subtract(b, &lower, tol()).map(|_| ()).map_err(short)
    });
    say("split by a plane across the band", || {
        let p = topo::SplitPlane {
            origin: Point3::new(0.0, y, 0.0),
            normal: geom_core::UnitVec3::new(
                Vec3::new(0.0, 1.0, 0.0),
                "cut",
                geom_core::Band::linear(tol()).unwrap(),
            )
            .map_err(short)?,
        };
        topo::split(b, &p, tol()).map(|_| ()).map_err(short)
    });
}

/// A plane cylinder bored through the band alone, clear of its seam and its long edges.
pub fn bored(b: &AtRestBody<f64>, r: f64) {
    let at = geom_core::RigidMotion::axes_xy(Point3::new(0.0, crate::proxy::H * 0.5, -0.03));
    let pin = crate::witness::rod::<f64>(profile::SketchPlane::from_frame(at), r, 0.06);
    say(
        &format!("subtract, a cross hole of radius {r} through the band and its walls"),
        || topo::subtract(b, &pin, tol()).map(|_| ()).map_err(short),
    );
}

fn cap_rims(b: &Body<f64>) -> Vec<EdgeKey> {
    b.edges()
        .map(|(e, _)| e)
        .filter(|e| {
            let k: Vec<String> = crate::witness::faces_of(b, *e)
                .iter()
                .map(|f| crate::witness::kind(b.face_surface(*f).unwrap()))
                .collect();
            k.contains(&"Plane".into()) && k.contains(&"Cylinder".into())
        })
        .collect()
}

pub fn blends(b: &AtRestBody<f64>, rings: &[EdgeKey]) {
    let rims = cap_rims(b);
    say("fillet each cap rim beside the band, 1 mm", || {
        sweep::blend::fillet_edges(b, &rims, 0.001, tol())
            .map(|_| ())
            .map_err(|e| short(e.error))
    });
    say("chamfer each cap rim beside the band, 1 mm", || {
        sweep::chamfer::chamfer_edges(b, &rims, 0.001, tol())
            .map(|_| ())
            .map_err(|e| short(e.error))
    });
    say("fillet the band's own long edge", || {
        sweep::blend::fillet_edges(b, &rings[..1], 0.0005, tol())
            .map(|_| ())
            .map_err(|e| short(e.error))
    });
    say("chamfer the band's own long edge", || {
        sweep::chamfer::chamfer_edges(b, &rings[..1], 0.0005, tol())
            .map(|_| ())
            .map_err(|e| short(e.error))
    });
}

fn run(join: Join, wave: f64, which: Slot, said: Said) {
    run_at(join, wave, crate::proxy::env("SPANS", 32), which, said);
}

fn run_at(join: Join, wave: f64, spans: usize, which: Slot, said: Said) {
    println!("== consumers of {join:?} wave {wave} {which:?} {said:?}");
    let p: Proxy = match proxy(join, wave, spans, which, said) {
        Ok(p) => p,
        Err(e) => return println!("  BUILD: {e}"),
    };
    match finish(&p) {
        Ok(b) => {
            all(&b, (crate::proxy::R1, crate::proxy::H / 2.0));
            blends(&b, &p.rings);
            bored(&b, 0.0007);
            bored(&b, 0.003);
        }
        Err(e) => println!("  {e}"),
    }
    let _ = cyl_cyl::<f64>;
}

#[test]
fn consumers_creased_nurbs() {
    run(Join::Creased, 0.002, Slot::Nurbs, Said::Witness);
}
#[test]
fn consumers_smooth_nurbs() {
    run(Join::Smooth, 0.002, Slot::Nurbs, Said::Tangent);
}
#[test]
fn consumers_smooth_nurbs_iso() {
    run(Join::Smooth, 0.002, Slot::Nurbs, Said::Iso);
}
#[test]
fn consumers_smooth_nurbs_onpair() {
    run(Join::Smooth, 0.002, Slot::Nurbs, Said::OnPair);
}
#[test]
fn consumers_creased_approx() {
    run(Join::Creased, 0.002, Slot::Approx, Said::Witness);
}
#[test]
fn consumers_smooth_approx() {
    run(Join::Smooth, 0.002, Slot::Approx, Said::Tangent);
}
#[test]
fn consumers_flat_creased_nurbs() {
    run(Join::Creased, 0.0, Slot::Nurbs, Said::Witness);
}
#[test]
fn consumers_smooth_approx_iso() {
    run(Join::Smooth, 0.002, Slot::Approx, Said::Iso);
}

#[test]
fn consumers_smooth_rational() {
    run_at(Join::Smooth, 0.0, 0, Slot::Nurbs, Said::Iso);
}
#[test]
fn consumers_creased_nurbs_iso() {
    run(Join::Creased, 0.002, Slot::Nurbs, Said::Iso);
}
#[test]
fn consumers_flat_smooth_approx_iso() {
    run(Join::Smooth, 0.0, Slot::Approx, Said::Iso);
}
#[test]
fn consumers_flat_creased_approx() {
    run(Join::Creased, 0.0, Slot::Approx, Said::Witness);
}
#[test]
fn consumers_tee() {
    println!("== consumers of the un-blended tee");
    let r = crate::witness::tee::<f64>().unwrap();
    // The tee's run is along z and its branch along x: the cuts are taken in y, across both.
    all(&r.body().unwrap().body, (0.01, 0.0));
}

#[test]
fn consumers_flat_creased_iso_on_approx() {
    run(Join::Creased, 0.0, Slot::Approx, Said::Iso);
}
