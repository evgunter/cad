//! Review probe, PR 11017: half a lemon's cap, two meridians half a turn apart
//! that meet at one apex, closed by the half parallel. Does the walk still say
//! on which side the OTHER apex lies, at f64 and at Interval?
#![allow(clippy::all, clippy::pedantic, missing_docs)]
use geom::Curve3;
use geom_brep::chart_singularity::{Singularity, holds, singular_points, walk_loop};
use geom_brep::props::LoopEdge;
use geom_core::{Band, Decide, Interval, Point3, Real, Size, Tol, Vec3};

fn cap<T: Decide>(name: &str, phi: f64, exact_pi: bool) {
    let f = T::from_f64;
    let (major, minor) = (-0.5, 1.0);
    let sheet = geom::Surface::Spindle {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        sheet: geom::SpindleSheet::fixture(f(major), f(minor), Tol::witness()),
    };
    let z = Vec3::unit_z();
    // The meridian at azimuth `u`, its parameter the tube angle.
    let meridian = |dir: Vec3<T>| {
        Curve3::circle(Point3::origin() + dir * f(major), dir.cross(z), Size::fixture(f(minor)), dir)
    };
    let u = if exact_pi { T::pi() } else { f(phi) };
    let d0 = Vec3::unit_x();
    let d1 = if exact_pi { Vec3::new(f(-1.0), f(0.0), f(0.0)) } else { Vec3::new(u.cos(), u.sin(), f(0.0)) };
    let v1 = T::pi() / f(3.0);
    let parallel = Curve3::circle(Point3::origin(), z, Size::fixture(f(major + minor)), d0);
    let edges = [
        LoopEdge::hand_built(meridian(d0), f(0.0), v1, true, 0, 1),
        LoopEdge::hand_built(meridian(d1), f(0.0), v1, false, 1, 2),
        LoopEdge::hand_built(parallel, f(0.0), u, false, 2, 0),
    ];
    let band = Band::linear(Tol::witness()).unwrap();
    let chart = geom::ChartInverse::of(&sheet).unwrap();
    let walk = walk_loop(&chart, &singular_points(&sheet), &edges, band);
    let far = [geom_brep::FaceSense::ALONG, geom_brep::FaceSense::AGAINST]
        .map(|s| holds(&sheet, &[&edges], s, Singularity::SheetApexDown, band).map_err(|_| "UNREAD"));
    println!("{name} turn {}: walk {}, far apex (aligned, reversed) {far:?}",
        if exact_pi { "pi".into() } else { phi.to_string() },
        walk.map_or("NONE".into(), |w| format!("winding {}", w.winding())));
}

fn main() {
    for (phi, exact) in [(0.0, true), (3.0, false), (1.0, false)] {
        cap::<f64>("f64     ", phi, exact);
        cap::<Interval>("Interval", phi, exact);
    }
}
