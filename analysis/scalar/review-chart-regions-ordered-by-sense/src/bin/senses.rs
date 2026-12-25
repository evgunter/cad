//! Every face of a corpus of bodies, as built, moved and mirrored: read against
//! itself in its own chart, with its sense as stored and turned.
use geom::Surface;
use geom_core::{Band, Point3, Tol, Vec3};
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::test_support as s;
use sweep::Revolution;
use topo::*;
fn main() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    std::panic::set_hook(Box::new(|_| {}));
    let mut corpus: Vec<(&str, Box<dyn Fn() -> Body<f64>>)> = vec![
        ("cube", Box::new(move || s::cube(1.0, tol))),
        ("dome", Box::new(move || s::dome(1.0, tol))),
        ("spool", Box::new(move || s::spool(Revolution::Full, tol))),
        ("spool part", Box::new(move || s::spool(Revolution::Partial(1.3), tol))),
        ("spool part-", Box::new(move || s::spool(Revolution::Partial(-1.3), tol))),
        ("lantern", Box::new(move || s::lantern(tol))),
        ("lentil", Box::new(move || s::lentil(tol))),
        ("zone", Box::new(move || s::sphere_zone(0.5, Revolution::Partial(1.0), tol))),
        ("zone full", Box::new(move || s::sphere_zone(0.5, Revolution::Full, tol))),
        ("bowl", Box::new(move || s::bowl(tol))),
        ("boss", Box::new(move || s::boss(true, tol))),
        ("domed_boss", Box::new(move || s::domed_boss(0.5, tol))),
        ("bored", Box::new(move || s::bored_cylinder(0.3, 0.2, 0.4, tol))),
        ("waisted", Box::new(move || s::waisted(tol))),
        ("hemi", Box::new(move || s::hemisphere_on_flat_base(1.0, tol))),
        ("elbow", Box::new(move || s::swept_elbow(tol))),
        ("loft", Box::new(move || s::loft_prism(tol))),
        ("lofted cyl", Box::new(move || s::lofted_cylinder(1.0, tol))),
        ("ball", Box::new(move || s::ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0), tol))),
        ("pocket", Box::new(move || s::pocket_die(0.3, 0.3, 0.3, tol))),
        ("cavity", Box::new(move || s::domed_cavity(tol))),
    ];
    for a in [1.3, -1.3, 3.0] {
        // cone, cylinder and torus walls, cut by the wedge's caps
        corpus.push(("wedge", Box::new(move || s::revolved_about_y(s::corners(&[(1.0, 0.0), (2.0, 0.0), (1.5, 1.0), (1.0, 1.0)]), Revolution::Partial(a), tol))));
        corpus.push(("wedge cone-in", Box::new(move || s::revolved_about_y(s::corners(&[(1.0, 0.0), (3.0, 0.0), (3.0, 1.0), (2.0, 1.0)]), Revolution::Partial(a), tol))));
        corpus.push(("tube", Box::new(move || s::revolved_about_y(vec![(geom_core::Point2::new(2.0, 0.0), 1.0), (geom_core::Point2::new(3.0, 0.0), 1.0)], Revolution::Partial(a), tol))));
    }
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for (name, make) in &corpus {
        let Ok(body) = catch_unwind(AssertUnwindSafe(|| make())) else { println!("{name}: not built"); continue };
        let n = Vec3::new(0.48, 0.6, 0.64);
        let refl = Reflection::across(Point3::new(0.3, -0.2, 0.1), n, tol).unwrap();
        let mirrored = mirror_body(&body, &refl, tol).map(|mut m| { let _ = mint_pcurves(&mut m, tol); m });
        let back = mirrored.as_ref().ok().and_then(|m| mirror_body(m, &Reflection::across(Point3::origin(), Vec3::unit_x(), tol).unwrap(), tol).ok()).map(|mut m| { let _ = mint_pcurves(&mut m, tol); m });
        let cases = [("as built", Some(body.clone())), ("mirrored", mirrored.ok()), ("twice", back)];
        for (what, b) in cases {
            let Some(b) = b else { println!("{name} {what}: none"); continue };
            for (f, face) in b.faces() {
                let kind = match b.face_surface(f) { Ok(Surface::Plane { .. }) => "plane", Ok(Surface::Cylinder { .. }) => "cylinder", Ok(Surface::Cone { .. }) => "cone", Ok(Surface::Sphere { .. }) => "sphere", Ok(Surface::Torus { .. }) => "torus", Ok(Surface::Spindle { .. }) => "spindle", Ok(_) => "spline", _ => "?" };
                let w = |r: &Result<ChartOverlap, ChartRegionError>| match r { Ok(o) => format!("{o:?}"), Err(e) => format!("{e:?}").chars().take_while(|c| c.is_alphanumeric()).collect() };
                let own = chart_region_overlap(&b, f, &b, f, band);
                let turned = b.flipped_face_sense_for_tests(f, tol).map(|t| chart_region_overlap(&t, f, &t, f, band));
                if matches!(own, Err(ChartRegionError::SenseInverted { .. })) { println!("BAD {name} {what} {kind} {:?} is inside-out", f); }
                if own.is_ok() && matches!(turned, Some(Ok(_))) { println!("BAD {name} {what} {kind} {f:?} reads turned"); }
                *tally.entry(format!("{what:9} {kind:8} {:?} own {} turned {}", face.sense, w(&own), turned.as_ref().map_or("-".into(), w))).or_default() += 1;
            }
        }
    }
    for (k, v) in tally { println!("{v:5} {k}"); }
}
