//! **A cylinder, sphere or torus against a NURBS wall, read whole on
//! the 1×2 trace** (`geom_brep::ImplicitSection`): every open branch
//! between the boundary pass's crossings, every closed loop, and the
//! accounting that they are all of them.
//!
//! Every wall here is a chart that is not a graph over its own
//! parameters: its `u` and `v` run along other world axes than the
//! obvious ones, one reversed, so a pcurve whose feet were swapped or
//! read off the wrong chart sends its image off the carrier, and the
//! rows read the image back against the carrier.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, NurbsSurface, Surface};
use geom_brep::ssi::BranchEnd;
use geom_brep::ssi::{OneArcRefusal, RefineStop};
use geom_brep::{
    CarriedComponent, ChartAxis, ImplicitSection, SectionRead, SectionReading, SsiDomain, SsiError,
    SsiLane, SsiOutcome,
};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Vec3};

use crate::shared::tol::{band, eps};

/// A clamped single-span knot vector of degree `p` over `[0, 1]`.
fn span(p: usize) -> KnotVector {
    let mut k = vec![0.0; p + 1];
    k.extend(vec![1.0; p + 1]);
    KnotVector::clamped(k, p).unwrap()
}

/// The single-span wall of degrees `(p, q)` whose control point `(i, j)`
/// is `c(i, j)`, unit weights.
fn patch(p: usize, q: usize, c: impl Fn(usize, usize) -> Point3<f64>) -> NurbsSurface<f64> {
    let control = (0..=p)
        .flat_map(|i| (0..=q).map(move |j| (i, j)))
        .map(|(i, j)| c(i, j))
        .collect();
    NurbsSurface::new(span(p), span(q), control, vec![1.0; (p + 1) * (q + 1)]).unwrap()
}

/// **The strip**: `x = 4v − 2` along `v`, `y = ½ − u` along `u`
/// (reversed), and `z = ½ − 0.8v + 0.8v²`, so `z = 0.3 + 0.05x²`: a
/// gently bent strip `4` long in `x` and `1` wide in `y`.
fn strip() -> NurbsSurface<f64> {
    let (x, y, z) = ([-2.0, 0.0, 2.0], [0.5, -0.5], [0.5, 0.1, 0.5]);
    patch(1, 2, |i, j| Point3::new(x[j], y[i], z[j]))
}

/// **The bumped plate**: `x = 1 − 2v`, `y = 2u − 1` over `[−1, 1]²`, at
/// height `0.2`, its middle control point raised to `0.6`.
fn bumped_plate() -> NurbsSurface<f64> {
    patch(2, 2, |i, j| {
        let z = if i == 1 && j == 1 { 0.6 } else { 0.2 };
        Point3::new(1.0 - f64::from(j as u32), f64::from(i as u32) - 1.0, z)
    })
}

/// **The flat plate** `z = h` over `[−2, 2]²`, `x = 2 − 4v`, `y = 4u − 2`.
fn flat_plate(h: f64) -> NurbsSurface<f64> {
    patch(1, 1, |i, j| {
        Point3::new(2.0 - 4.0 * j as f64, 4.0 * i as f64 - 2.0, h)
    })
}

fn sphere(center: Point3<f64>, radius: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: geom::Frame::new(center, Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    }
}

fn cylinder(radius: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    }
}

fn torus(major: f64, minor: f64) -> Surface<f64> {
    Surface::Torus {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
    }
}

fn domain() -> SsiDomain {
    SsiDomain {
        center: Point3::new(0.0, 0.0, 0.3),
        half_extent: 3.0,
        extent: 1.0,
        floor_scale: 1.0,
    }
}

/// The section read whole.
fn whole(partner: &Surface<f64>, wall: &NurbsSurface<f64>) -> SsiOutcome {
    ImplicitSection::of(partner, wall, domain(), band())
        .expect("the section")
        .all()
        .expect("every branch")
}

/// **Every branch lies on both surfaces, and its wall pcurve is its
/// carrier's chart path.** Dense samples of each carrier lie within a
/// few ε of the partner (its residual) and of the wall (the wall's image
/// of the pcurve at the same parameter); the branch carries no pcurve on
/// the partner, which has no chart. Red against swapped feet (the image
/// lands across the strip from the carrier) and against a pcurve on the
/// partner's side.
fn on_both(partner: &Surface<f64>, wall: &NurbsSurface<f64>, out: &SsiOutcome, what: &str) {
    for (k, b) in out.branches.iter().enumerate() {
        assert!(
            b.pcurve_a.is_none(),
            "{what} branch {k}: a pcurve on the partner"
        );
        let pc = b.pcurve_b.as_ref().expect("the wall's pcurve");
        let (t0, t1) = b.params();
        let (mut off_partner, mut off_wall) = (0.0_f64, 0.0_f64);
        for i in 0..=200 {
            let t = t0 + (t1 - t0) * f64::from(i) / 200.0;
            let p = b.carrier().eval(t);
            off_partner = off_partner.max(geom_brep::implicit_residual(partner, p).abs());
            let uv = pc.eval(t);
            off_wall = off_wall.max(wall.eval(uv.x, uv.y).distance(p));
        }
        assert!(
            off_partner <= 4.0 * eps(),
            "{what} branch {k}: {off_partner:e} m off the partner"
        );
        assert!(
            off_wall <= 4.0 * eps(),
            "{what} branch {k}: its pcurve's image is {off_wall:e} m off its carrier"
        );
    }
    assert!(
        out.exhaustiveness.accounted > 0,
        "{what}: the accounting banked no tube: {}",
        out.exhaustiveness
    );
}

/// **A sphere cuts the strip in two open arcs, each from one long side
/// to the other.** The unit sphere about the origin meets the bent strip
/// where `x ≈ ±0.93`, each arc running across the strip's width, from
/// its `u = 0` side to its `u = 1` side: two branches, each a rim branch
/// whose ends are on those two sides, one on each side of `x = 0`. Red
/// against the march's crossing pairing scrambled (an arc joining two
/// crossings of one side, or both ends on one arc's side), and against
/// the rim branch's ends read on the wrong axis.
#[test]
fn a_sphere_cuts_the_strip_in_two_arcs_across_it() {
    let (s, w) = (sphere(Point3::new(0.0, 0.0, 0.0), 1.0), strip());
    let out = whole(&s, &w);
    assert_eq!(out.branches.len(), 2, "two arcs: {:?}", out.branches.len());
    assert!(out.boundary.is_empty(), "no boundary region");
    on_both(&s, &w, &out, "sphere × strip");
    let mut sides = Vec::new();
    for b in &out.branches {
        let BranchEnd::Rim { from, to } = b.end else {
            panic!("an open arc ends on the rim: {:?}", b.end);
        };
        for end in [from, to] {
            assert_eq!(end.side.fixed, ChartAxis::U, "an end on a u side: {end:?}");
        }
        assert_ne!(from.side.end, to.side.end, "the arc runs across the strip");
        sides.push(b.carrier().eval(b.params().0).x.signum());
    }
    assert!(
        sides[0] * sides[1] < 0.0,
        "one arc each side of x = 0: {sides:?}"
    );
}

/// **The sphere and the strip a kilometre out cut in the same two
/// arcs.** The unit sphere and the strip moved to `(10³, −10³, 500)`,
/// read whole at ε 1e-9 (its own band): two branches, as at the origin.
/// One float spacing there is past 1e-13 m, so limb 1's foot on the
/// strip's chart stops on its own iterates rather than its cosine, and
/// its best iterate is read at the band
/// (`work/sectarms/a-chart-limb-1-foot-refuses-a-pose-far-from-the-origin.md`).
/// Red against a foot accepted only within an absolute distance, or a
/// stopped foot read as a refusal whatever its distance.
#[test]
fn a_sphere_cuts_the_strip_a_kilometre_out_in_the_same_two_arcs() {
    let o = Vec3::new(1e3, -1e3, 500.0);
    let s = sphere(Point3::new(0.0, 0.0, 0.0) + o, 1.0);
    let w = strip().map_points(|p| p + o);
    let domain = SsiDomain {
        center: Point3::new(0.0, 0.0, 0.3) + o,
        ..domain()
    };
    let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
    let out = ImplicitSection::of(&s, &w, domain, band)
        .and_then(|section| section.all())
        .unwrap_or_else(|e| panic!("the far section reads whole: {e:?}"));
    assert_eq!(out.branches.len(), 2, "two arcs: {:?}", out.branches.len());
}

/// **A vertical cylinder cuts the bumped plate in one interior loop.**
/// The cylinder of radius ½ about the `z` axis meets the plate over the
/// circle `x² + y² = ¼`, inside the plate's rectangle, its height rising
/// and falling with the bump: one closed branch, found from the seeds,
/// no crossing and no region. Red against the accounting excluding cells
/// it has not read clear, or skipping the tube check: the loop goes
/// unread and the accounting does not close.
#[test]
fn a_cylinder_cuts_a_bumped_plate_in_one_loop() {
    let (c, w) = (cylinder(0.5), bumped_plate());
    let out = whole(&c, &w);
    assert_eq!(out.branches.len(), 1, "one loop");
    assert!(
        matches!(out.branches[0].end, BranchEnd::Closed),
        "the loop is closed: {:?}",
        out.branches[0].end
    );
    on_both(&c, &w, &out, "cylinder × plate");
    // A loop has no start (C11): its carrier is periodic.
    let carrier = out.branches[0].carrier();
    assert!(
        matches!(carrier, Curve3::Periodic(_)),
        "a loop's fitted carrier"
    );
    let (t0, t1) = out.branches[0].params();
    let rho = (0..64)
        .map(|k| carrier.eval(t0 + (t1 - t0) * f64::from(k) / 64.0))
        .map(|p| (p.x.hypot(p.y) - 0.5).abs())
        .fold(0.0, f64::max);
    assert!(rho < 0.05, "the loop rides the cylinder: {rho}");
}

/// **A torus cuts a flat plate in two loops.** The ring torus `(1,
/// 0.3)` about the `z` axis meets the plate `z = 0.1` in the circles of
/// radii `1 ± √0.08`: two closed branches, one about the other. Red
/// against limb 3's tube read without `‖∇f‖`, whose quartic form is far
/// from a unit here.
#[test]
fn a_torus_cuts_a_flat_plate_in_two_loops() {
    let (t, w) = (torus(1.0, 0.3), flat_plate(0.1));
    let out = whole(&t, &w);
    assert_eq!(out.branches.len(), 2, "two loops");
    let mut radii: Vec<f64> = out
        .branches
        .iter()
        .map(|b| {
            assert!(matches!(b.end, BranchEnd::Closed), "{:?}", b.end);
            let p = b.carrier().eval(b.params().0);
            p.x.hypot(p.y)
        })
        .collect();
    radii.sort_by(f64::total_cmp);
    let r = 0.08_f64.sqrt();
    assert!(
        (radii[0] - (1.0 - r)).abs() < 1e-6 && (radii[1] - (1.0 + r)).abs() < 1e-6,
        "the loops' radii {radii:?}"
    );
    on_both(&t, &w, &out, "torus × plate");
}

/// **`branch_at` answers the arc its seed settles on, and `all` keeps
/// it.** A seed beside the strip's `x > 0` arc returns a branch whose
/// carrier lies at `x > 0`; reading the rest whole gives the two arcs,
/// that one among them. Red against a seed settled on the wrong chart
/// coordinate (it leaves the strip and refuses).
#[test]
fn branch_at_answers_the_arc_its_seed_settles_on() {
    let (s, w) = (sphere(Point3::new(0.0, 0.0, 0.0), 1.0), strip());
    let mut section = ImplicitSection::of(&s, &w, domain(), band()).expect("the section");
    let SectionReading::Branch(b) = section
        .branch_at(Point3::new(0.95, 0.1, 0.35))
        .expect("the seed settles on an arc")
    else {
        panic!("a branch, not a region");
    };
    let at = b.carrier().eval(b.params().0);
    assert!(at.x > 0.5, "the arc at x > 0: {at:?}");
    let out = section.all().expect("every branch");
    assert_eq!(out.branches.len(), 2, "the two arcs");
}

/// **A sphere of radius 100 cuts the strip in two arcs near its ends.**
/// The sphere about `(0, 0, −99.5)`, its top `0.2` above the strip's
/// middle, meets the strip where its fall `≈ x²/200` meets the strip's
/// rise, at `x ≈ ±1.9`: two arcs across the strip, each on both
/// surfaces. The canonical form's divisor here is `2R = 200`, so every
/// reading that crosses the form to metres is read far from a unit: red
/// against limb 2 reading the sphere's composite with no divisor (its
/// hull over-reads the fit's deviation two hundred fold).
#[test]
fn a_large_sphere_cuts_the_strip_in_two_arcs() {
    let (s, w) = (sphere(Point3::new(0.0, 0.0, -99.5), 100.0), strip());
    let out = whole(&s, &w);
    assert_eq!(out.branches.len(), 2, "two arcs");
    on_both(&s, &w, &out, "large sphere × strip");
    for b in &out.branches {
        let x = b.carrier().eval(b.params().0).x.abs();
        assert!(
            (1.5..2.0).contains(&x),
            "an arc near an end of the strip: {x}"
        );
    }
}

/// **A sphere of radius 10⁴ cuts the strip in two arcs.** The sphere
/// about `(0, 0, 0.45 − 10⁴)`, its top `0.15` above the strip's middle
/// and nearly flat across the strip, meets it near `x = ±√3`: two arcs
/// across the strip, each on both surfaces. The canonical form's divisor
/// here is `2·10⁴`: red against limb 2 reading the sphere's composite
/// with no divisor (its hull over-reads the fit's deviation twenty
/// thousand fold, past the band).
///
/// Where `f64` at the sphere's own reach cannot read the section well
/// inside ε (at ε = 1e-12, the spacing of floats near 10⁴ is 1.8e-12),
/// the section refuses: the wall's points stand 10⁴ m from the sphere's
/// centre wherever the scene is placed, so no anchor brings them nearer.
/// Either the tube is left undecided as one arc, or limb 2 reads the form
/// at its rounding however many samples the carrier takes (19 to 21
/// spacings of floats near 10⁸ over the divisor, about 1.5e-11 m) until
/// the branch's steps are spent. It certifies wherever ε is at least 1e-9.
#[test]
fn a_very_large_sphere_cuts_the_strip_in_two_arcs() {
    let r = 1.0e4;
    let (s, w) = (sphere(Point3::new(0.0, 0.0, 0.45 - r), r), strip());
    let section = ImplicitSection::of(&s, &w, domain(), band()).expect("the section");
    match section.all() {
        Ok(out) => {
            assert_eq!(out.branches.len(), 2, "two arcs");
            on_both(&s, &w, &out, "very large sphere × strip");
        }
        Err(SsiError::TubeNotOneArc {
            cause: OneArcRefusal::Undecided(_) | OneArcRefusal::EndUndecided { .. },
            ..
        })
        | Err(SsiError::RefinementExhausted {
            stop: RefineStop::StepBudget { .. },
            ..
        }) if eps() < 1e-9 => {}
        Err(e) => panic!("the section at ε {:e}: {e:?}", eps()),
    }
}

/// The offset the folded strip and its cutting plane are moved by: far
/// out on every axis, inside the session box.
fn far() -> Vec3<f64> {
    Vec3::new(300.1, -520.7, 700.3)
}

/// The domain [`domain`] gives, centred on `(0, 0, 0.3)` moved by `o`.
fn domain_about(o: Vec3<f64>) -> SsiDomain {
    SsiDomain {
        center: Point3::new(0.0, 0.0, 0.3) + o,
        ..domain()
    }
}

/// The plane `z = 0.35` moved by `o`, its frame standing on `at`: it
/// cuts the strip moved by `o`, `z = 0.3 + 0.05x²`, in the two lines
/// `x = ±1`.
fn level_plane(o: Vec3<f64>, at: Point3<f64>) -> Surface<f64> {
    let at = Point3::new(at.x, at.y, 0.35 + o.z);
    Surface::Plane {
        frame: geom::Frame::new(at, Vec3::unit_z(), Vec3::unit_x()),
    }
}

/// How many components `pair_section` lists for `partner` and `wall`
/// read whole, each a fitted carrier that holds; the refusal, printed,
/// otherwise.
fn pair_section_components(
    partner: &Surface<f64>,
    wall: &NurbsSurface<f64>,
    center: Point3<f64>,
    band: geom_core::Band,
) -> Result<usize, String> {
    use geom_brep::{ClassCarrier, Components, ExtentBall};
    let s = Surface::Nurbs(std::sync::Arc::new(wall.clone()));
    let ball = ExtentBall::fixture(center, 3.0);
    let read = geom_brep::pair_section(partner, &s, Some(ball), Some(SsiLane::marched()), band)
        .map_err(|e| format!("classified: {e:?}"))?;
    let SectionRead::Built(section) = read else {
        return Err("read elsewhere".into());
    };
    let whole = section
        .read_whole(Some(SsiLane::marched()), band)
        .map_err(|e| format!("read whole: {e:?}"))?;
    match whole.components() {
        Components::Counted(listed) => {
            for c in listed {
                match &c.carrier {
                    ClassCarrier::Fitted(f) => {
                        f.as_ref().as_ref().map_err(|e| format!("a fit: {e:?}"))?;
                    }
                    other => return Err(format!("not fitted: {other:?}")),
                }
            }
            Ok(listed.len())
        }
        other => Err(format!("not counted: {other:?}")),
    }
}

/// **A plane across the far folded strip certifies at every door, read
/// about the pair's own point.** The plane `z = 0.35` across the strip,
/// both moved by `(300.1, −520.7, 700.3)`, at each admitted ε
/// (`crate::shared::tol::ADMITTED_EPS`): `plane_nurbs_ssi` and
/// `pair_section` read whole each certify the two lines, the reading at a
/// seed on each line ([`ImplicitSection::read_about`]) certifies that
/// line, and each branch lies on both moved surfaces. They
/// certify read in world coordinates too, so this row holds the answer and
/// not the re-posing. The section read whole on the
/// world operands is no door of these: only its march is read about the
/// anchor, and its one-arc walk refuses here
/// (`work/ssi/the-implicit-section-read-whole-certifies-a-far-pair-in-world-coordinates.md`).
/// At 5e-12 both readings certify.
#[test]
fn a_far_plane_across_the_folded_strip_certifies_read_about_its_own_point() {
    let o = far();
    let wall = strip().map_points(|q| q + o);
    let plane = level_plane(o, Point3::new(0.0, 0.0, 0.0) + o);
    let d = domain_about(o);
    for eps in crate::shared::tol::ADMITTED_EPS {
        let band = geom_core::Band::linear_at(geom_core::Tol::witness(), eps).unwrap();
        let what = format!("ε {eps:e}");
        let on_both = |b: &geom_brep::SsiBranch, which: &str| {
            for t in [0.1, 0.5, 0.9] {
                let q = b
                    .carrier()
                    .eval(b.params().0 + (b.params().1 - b.params().0) * t);
                let on_plane = geom_brep::implicit_residual(&plane, q).abs();
                let on_wall = wall.project(q).best.expect("the foot").distance;
                assert!(
                    on_plane <= 2.0 * eps && on_wall <= 2.0 * eps,
                    "{what}: {which} at {t}: {on_plane:e} off the plane, {on_wall:e} off the wall"
                );
            }
        };
        let door = geom_brep::ssi::plane_nurbs_ssi(&plane, &wall, d, band)
            .unwrap_or_else(|e| panic!("{what}: plane_nurbs_ssi: {e:?}"));
        assert_eq!(door.branches.len(), 2, "{what}: plane_nurbs_ssi");
        for (k, b) in door.branches.iter().enumerate() {
            on_both(b, &format!("plane_nurbs_ssi's branch {k}"));
        }
        for x in [-1.0, 1.0] {
            let seed = Point3::new(x, 0.0, 0.35) + o;
            match ImplicitSection::read_about(
                &plane,
                (&wall, geom_brep::ChartedNurbs::mint),
                d,
                band,
                seed,
            ) {
                Ok(Ok(geom_brep::SectionAt::Branch(b))) => {
                    on_both(&b, &format!("the reading at x = {x}"));
                }
                other => panic!("{what}: the reading at x = {x}: {other:?}"),
            }
        }
        assert_eq!(
            pair_section_components(&plane, &wall, d.center, band),
            Ok(2),
            "{what}: pair_section"
        );
    }
}

/// **A far plane's origin is re-posed with its wall at every door.** The
/// plane `z = 0.35` across the far strip, its frame standing on
/// `x = −400.3`, 700 m across zero from the wall: each door reads the
/// pair about the anchor of the wall's net and the plane's origin, so
/// `x` is read about zero, and certifies the two lines: at the run's ε
/// through `plane_nurbs_ssi`, the reading at a seed
/// ([`ImplicitSection::read_about`]) and `pair_section`, and at 1e-9
/// through the section read whole. Read about
/// the wall's net alone, `x` would be read about 298.1, and the origin's
/// subtraction rounds (checked below), which the re-posing refuses as a
/// kernel bug: red under a door that hands the anchor no partner.
#[test]
fn a_far_planes_origin_is_re_posed_with_its_wall_at_every_door() {
    let o = far();
    let origin_x = -400.3;
    let wall = strip().map_points(|q| q + o);
    let plane = level_plane(o, Point3::new(origin_x, o.y, 0.0));
    let x0 = wall
        .control()
        .iter()
        .map(|p| p.x)
        .fold(f64::INFINITY, f64::min);
    assert_ne!(
        geom_core::exact::two_sum(origin_x, -x0).1,
        0.0,
        "about the wall's own x, {x0:e}, the origin's x rounds"
    );
    let d = domain_about(o);
    let door = geom_brep::ssi::plane_nurbs_ssi(&plane, &wall, d, band())
        .unwrap_or_else(|e| panic!("plane_nurbs_ssi: {e:?}"));
    assert_eq!(door.branches.len(), 2, "plane_nurbs_ssi");
    // The section read whole re-poses its march alone and certifies on
    // the world operands, which refuse the one-arc walk at the least ε
    // (`work/ssi/the-implicit-section-read-whole-certifies-a-far-pair-in-world-coordinates.md`);
    // its re-posing reads the origin at any ε, so it is read at 1e-9.
    let read = whole_at(&plane, &wall, d);
    assert_eq!(read.branches.len(), 2, "the section read whole");
    let seed = Point3::new(1.0, 0.0, 0.35) + o;
    match ImplicitSection::read_about(
        &plane,
        (&wall, geom_brep::ChartedNurbs::mint),
        d,
        band(),
        seed,
    ) {
        Ok(Ok(geom_brep::SectionAt::Branch(b))) => {
            let q = b.carrier().eval(0.5 * (b.params().0 + b.params().1));
            assert!(
                geom_brep::implicit_residual(&plane, q).abs() <= 2.0 * eps(),
                "the branch at the seed lies on the plane"
            );
        }
        other => panic!("the reading at the seed: {other:?}"),
    }
    assert_eq!(
        pair_section_components(&plane, &wall, d.center, band()),
        Ok(2),
        "pair_section"
    );
}

/// The section of `partner` and `wall` over `d`, read whole at ε 1e-9.
fn whole_at(partner: &Surface<f64>, wall: &NurbsSurface<f64>, d: SsiDomain) -> SsiOutcome {
    let band = geom_core::Band::linear_at(geom_core::Tol::witness(), 1e-9).unwrap();
    ImplicitSection::of(partner, wall, d, band)
        .and_then(|s| s.all())
        .unwrap_or_else(|e| panic!("the section read whole: {e:?}"))
}

/// **A far plane whose origin has a coordinate that is not finite is
/// refused typed at every door, before it is read.** The plane `z = 0.35`
/// across the far strip, its frame's origin with one axis, or two, replaced
/// by NaN, `+inf` or `−inf`: the anchor reads each such axis about zero and
/// the strip's other axes about points of their own, nothing is subtracted
/// on a poisoned axis, and `plane_nurbs_ssi`, the section and the reading
/// at a seed each refuse the operand (`SsiError::OperandNotFinite`), where
/// a re-posing that checked a poisoned axis would panic. `pair_section`
/// refuses it as a degenerate operand too, except a plane whose origin is
/// infinite along its own normal (`z`) and finite elsewhere, which it
/// answers with no section and which this row leaves out
/// (`work/green/pair-section-answers-no-section-for-a-plane-whose-origin-is-infinite-along-its-normal.md`).
#[test]
fn a_far_plane_with_an_origin_coordinate_not_finite_is_refused_typed_at_every_door() {
    let o = far();
    let wall = strip().map_points(|q| q + o);
    let d = domain_about(o);
    let at = Point3::new(0.0, 0.0, 0.35) + o;
    let bad = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let mut cases: Vec<Vec<(usize, f64)>> = (0..3)
        .flat_map(|axis| bad.map(|b| vec![(axis, b)]))
        .collect();
    for (a1, a2) in [(0, 1), (0, 2), (1, 2)] {
        for b1 in bad {
            for b2 in bad {
                cases.push(vec![(a1, b1), (a2, b2)]);
            }
        }
    }
    for poison in cases {
        let mut origin = at.to_array();
        for &(axis, b) in &poison {
            origin[axis] = b;
        }
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::from_array(origin), Vec3::unit_z(), Vec3::unit_x()),
        };
        let what = format!("origin {origin:?}");
        let not_finite =
            |r: &Result<_, SsiError>| matches!(r, Err(SsiError::OperandNotFinite { .. }));
        let door = geom_brep::ssi::plane_nurbs_ssi(&plane, &wall, d, band());
        assert!(not_finite(&door), "{what}: plane_nurbs_ssi: {door:?}");
        let read = ImplicitSection::of(&plane, &wall, d, band()).and_then(|s| s.all());
        assert!(
            not_finite(&read),
            "{what}: the section read whole: {read:?}"
        );
        let seed = Point3::new(1.0, 0.0, 0.35) + o;
        let at_seed = ImplicitSection::read_about(
            &plane,
            (&wall, geom_brep::ChartedNurbs::mint),
            d,
            band(),
            seed,
        );
        assert!(
            matches!(
                at_seed,
                Err(SsiError::OperandNotFinite { .. }) | Ok(Err(SsiError::OperandNotFinite { .. }))
            ),
            "{what}: the reading at the seed: {at_seed:?}"
        );
        // Infinite along the normal alone: the filed issue above.
        let along_normal_only = poison.len() == 1 && poison[0].0 == 2 && poison[0].1.is_infinite();
        if !along_normal_only {
            let pair = pair_section_components(&plane, &wall, d.center, band());
            assert!(
                pair.as_ref()
                    .is_err_and(|e| e.contains("DegenerateOperand")),
                "{what}: pair_section refuses a degenerate operand: {pair:?}"
            );
        }
    }
}

/// The one component `pair_section` carries of a plane's section with
/// `wall`, the plane named first.
fn carried_component(plane: &Surface<f64>, wall: &NurbsSurface<f64>) -> CarriedComponent<f64> {
    let wall = Surface::Nurbs(std::sync::Arc::new(wall.clone()));
    let lane = Some(SsiLane::marched());
    let read = geom_brep::pair_section(plane, &wall, None, lane, band()).unwrap();
    let SectionRead::Built(section) = read else {
        panic!("the section value builds a plane against a spline wall");
    };
    let carried = section
        .read_whole(lane, band())
        .unwrap()
        .carry(lane, band())
        .unwrap();
    let [component] = carried.components() else {
        panic!("one component: {:?}", carried.components());
    };
    component.clone()
}

/// **A section that goes once round a closed wall is a loop**, level and
/// tilted: its carrier is periodic, it winds round the wall and about no
/// plane, and its points stand on both surfaces, the seam's among them.
///
/// *Breaks if* the ring is listed as the arc between its two crossings of
/// the seam, or is not said to wind.
#[test]
fn a_section_round_a_closed_wall_is_one_loop_that_winds_round_it() {
    let wall = geom::test_support::walls::closed_wall();
    for tilt in [0.0, 0.25] {
        let normal = Vec3::new(-tilt, -0.5 * tilt, 1.0);
        let at = Point3::new(0.0, 0.0, 0.4);
        let frame = geom::Frame::new(at, normal / normal.norm(), Vec3::unit_y().cross(normal));
        let ring = carried_component(&Surface::Plane { frame }, &wall);
        assert!(ring.closed(), "{tilt}: {:?}", ring.shape);
        assert!(
            matches!(**ring.carrier(), Curve3::Periodic(_)),
            "{tilt}: {:?}",
            ring.carrier()
        );
        assert_eq!(ring.winds, [false, true], "{tilt}");
        let (lo, hi) = ring.span();
        let mut turned = 0.0;
        let mut before = ring.carrier().eval(lo);
        for k in 0..=64 {
            let p = ring.carrier().eval(lo + (hi - lo) * f64::from(k) / 64.0);
            let off_wall = (p.x.hypot(p.y) - 1.0).abs();
            let off_plane = (p - at).dot(normal).abs();
            assert!(
                off_wall <= eps() && off_plane <= 2.0 * eps(),
                "{tilt}: {off_wall:e} off the wall and {off_plane:e} off the plane"
            );
            turned += (before.x * p.y - before.y * p.x).asin();
            before = p;
        }
        let turn = std::f64::consts::TAU;
        assert!((turned.abs() - turn).abs() < 1e-3, "{tilt}: {turned}");
        // A site a rounding to either side of the seam reads the ring's own
        // start, and one that stands clear of it its own place.
        let on = |t: f64| ring.reads(ring.carrier().eval(t), band()).unwrap().unwrap();
        for aside in [-1e-3 * eps(), 0.0, 1e-3 * eps()] {
            let t = on(lo + aside);
            assert!(t == lo || t == hi, "{tilt}: {t} off {lo} by {aside:e}");
        }
        let clear = on(lo + 1e3 * eps());
        assert!(
            (clear - lo - 1e3 * eps()).abs() < eps(),
            "{tilt}: {clear} from {lo}"
        );
    }
}

/// **A section round a wall creased at its seam is an arc with two ends**,
/// at the crease: no smooth loop goes through it.
#[test]
fn a_section_round_a_wall_creased_at_its_seam_is_an_arc_between_its_two_sides() {
    let drop = [(0.0, 0.0), (2.0, -1.5), (2.0, 1.5), (0.0, 0.0)];
    let wall = patch(3, 1, |i, j| {
        Point3::new(drop[i].0, drop[i].1, f64::from(u8::try_from(j).unwrap()))
    });
    let plane = level_plane(Vec3::zero(), Point3::origin());
    let arc = carried_component(&plane, &wall);
    assert!(!arc.closed(), "{:?}", arc.shape);
    let (lo, hi) = arc.span();
    let gap = (arc.carrier().eval(hi) - arc.carrier().eval(lo)).norm();
    assert!(gap <= eps(), "{gap:e} between the ends");
}

/// **A branch's carrier stands within ε of the section, and not only of
/// the two surfaces, where they cross at a small angle.** The wall
/// `z = a·(y + f(x))` with `a = 1/600` and
/// `f = 0.28x + 0.04x³ − 0.38x⁵`, on `|x|, |y| ≤ 1`, meets the plane `z = 0`
/// on `y = −f(x)`, at an angle of about `a`: a carrier 600 ε off that curve is within
/// ε of both, so no certificate reads it. The curvature of `f` swings from
/// zero, where the march's step rung prices none, so its samples stand too far
/// apart there for the cubic through them. An edge cut on such a carrier ends
/// off its vertex.
///
/// Mutant: the samples not halved before the fit (`sampled_between` in
/// `ssi::refine` not called). The carrier stands tens of ε off.
#[test]
fn a_branch_at_a_small_angle_stands_within_eps_of_the_section() {
    let a = 1.0 / 600.0;
    // `f`'s Bernstein coefficients over `[-1, 1]`.
    let f = [0.06, -0.54, 0.332, -0.332, 0.54, -0.06];
    let wall = patch(5, 1, |i, j| {
        let (x, y) = (0.4 * i as f64 - 1.0, 2.0 * j as f64 - 1.0);
        Point3::new(x, y, a * (y + f[i]))
    });
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let out = geom_brep::ssi::plane_nurbs_ssi(&plane, &wall, domain(), band())
        .unwrap_or_else(|e| panic!("plane_nurbs_ssi: {e:?}"));
    assert_eq!(out.branches.len(), 1);
    let branch = &out.branches[0];
    let (t0, t1) = branch.params();
    let off = |k: u32| {
        let p = (branch.carrier()).eval(t0 + (t1 - t0) * f64::from(k) / 4000.0);
        let x = p.x;
        let (value, slope) = (
            x * (0.28 + x * x * (0.04 - 0.38 * x * x)),
            0.28 + x * x * (0.12 - 1.9 * x * x),
        );
        (p.y + value).abs() / slope.hypot(1.0)
    };
    let worst = (0..=4000).map(off).fold(0.0, f64::max);
    assert!(
        worst <= eps(),
        "{worst:e} off the section, at ε {:e}",
        eps()
    );
}
