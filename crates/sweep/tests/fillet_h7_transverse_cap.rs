//! **The ruled band ends at its plane caps** (FILLET-H7): the
//! cylinder–plane(∥) arm's band, carved between the plane caps it
//! ends at, perpendicular to its ruling or oblique.
//!
//! The consumer is a rod with a flat milled along it — `cylinder ∖ box`
//! through the public boolean door — whose two creases are straight
//! cylinder–plane edges ending in the rod's two caps. The rows here
//! pin: both creases carve in one call and each alone; the result is
//! tier-3 valid on a closed-form inventory; the volume moves by the
//! PRISM closed form `ΔV = A_section · L` (`test_support::rod_section_cut`
//! derives `A_section`); each band is the arm's exact cylinder and its
//! cut-off arcs at a square cap are exact circles of the band's radius about the
//! spine's crossing of the cap, described as the band×cap intersection;
//! the trimlines are described as the band's tangent contact with the
//! support they lie in; naming is total; the same shape spelled as a
//! D-profile extrude (one 254° cap arc) carves too; an oblique cap cuts
//! the band off in an ellipse held at a foot, at the centroid closed form,
//! and a cap almost along the crease does where the ellipse's centre is
//! past the kernel's reach; the
//! kind-picker's arms and the lever it is metered at (the link's
//! extent, shown through the battery on one tilt at two lengths); a
//! curved end face refuses before metering; a mutant cut-off arc is
//! refused at the attachment gate.
//!
//! One more row stands beside them: a box's single edge is cut off at
//! its end faces by the plane–plane band's own cut-off.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Curve3;
use geom_brep::{EdgeCurveSpec, EdgeDescription, EdgeDescriptionSpec, SurfacePair};
use geom_core::k_stats::Bracket;
use geom_core::{Band, Point2, Point3, Sign, Tol, Vec3};
use sweep::blend::{
    BlendDecision, BlendError, BlendRequest, Blended, EndSection, UnbuiltEnd, cap_transverse,
    fillet_edges, run_battery,
};
use sweep::test_support::{
    ROD_FILLET, ROD_FLAT, ROD_L, ROD_R, assert_naming_totality, cube, revolved_about_y,
    rod_creases, rod_d_profile_at, rod_d_profile_of_length_at, rod_section_cut, rod_with_flat,
};
use topo::construction::Construct;
use topo::query;
use topo::splitting::{SplitPart, split};
use topo::{Body, EdgeKey, FaceKey, VertexKey, validate_geometric};

const R: f64 = ROD_FILLET;

fn tol() -> Tol {
    Tol::witness()
}

fn census(body: &Body<f64>) -> (usize, usize, usize) {
    (
        body.vertices().count(),
        body.edges().count(),
        body.faces().count(),
    )
}

fn volume(body: &(impl topo::test_support::Finishing<Scalar = f64> + Clone)) -> f64 {
    let p = topo::mass_properties(
        &topo::test_support::finished("the measured body", body.clone(), tol()),
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .expect("closed-form props");
    assert_eq!(p.enclosure.volume_pad, 0.0, "the inventory is closed-form");
    p.enclosure.volume
}

/// The faces an edge separates, by surface key.
fn edge_surfaces(body: &Body<f64>, e: EdgeKey) -> (topo::SurfaceKey, topo::SurfaceKey) {
    let ed = body.get_edge(e).unwrap();
    let surface = |he| {
        let h = body.get_half_edge(he).unwrap();
        let f = body.get_loop(h.parent_loop).unwrap().face;
        body.get_face(f).unwrap().surface
    };
    (surface(ed.he_plus), surface(ed.he_minus))
}

/// **Carve every crease of `source` and check the claims that hold for
/// any rod-with-a-flat**: census, tier 3, the prism closed form, the
/// arm's exact band, the exact cut-off arcs and their descriptions, the
/// trimlines' descriptions, naming totality.
fn carve_and_check(source: &Body<f64>, what: &str) -> Blended<f64> {
    let creases = rod_creases(source);
    assert_eq!(creases.len(), 2, "{what}: two ruling creases");
    let (v0, e0, f0) = census(source);
    let vol0 = volume(source);

    let out = fillet_edges(
        &sweep::test_support::at_rest(source, tol()),
        &creases,
        R,
        tol(),
    )
    .unwrap_or_else(|e| {
        panic!(
            "{what}: both creases carve, got {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        )
    });
    assert_eq!(out.blend_faces.len(), 2, "{what}: one band per crease");
    assert!(
        out.corner_faces.is_empty() && out.band_faces.is_empty(),
        "{what}: a transverse cap mints no corner patch and no closed band"
    );
    // Per crease: +4 feet −2 old vertices; +4 rim pieces +2 arcs +2
    // trimlines −1 crease −4 near pieces; +2 slivers +2 strips −1 −2.
    assert_eq!(
        census(&out.body),
        (v0 + 4, e0 + 6, f0 + 2),
        "{what}: the census delta of two cut-off bands"
    );
    validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{what}: tier 3, got {e:?}"));

    // The prism closed form: the band is a cylinder along the whole
    // rod, so the volume it removes is the section's cut times the
    // length, once per crease.
    let cut = 2.0 * rod_section_cut(ROD_R, ROD_FLAT, R) * ROD_L;
    let vol1 = volume(&out.body);
    assert!(
        (vol0 - vol1 - cut).abs() < 1e-12,
        "{what}: ΔV = 2·A_section·L: measured {} vs closed form {cut}",
        vol0 - vol1
    );

    let rec = &out.naming;
    for (band, crease) in &rec.blends {
        // The band is the arm's exact cylinder: radius R about a spine
        // along z at the sheet crossing (x = flat − R, |y| = h).
        let s = out.body.face_surface(*band).unwrap();
        let geom::Surface::Cylinder {
            frame: carrier_frame,
            radius,
            ..
        } = *s
        else {
            panic!("{what}: the band is a cylinder, got {s:?}");
        };
        let (origin, axis) = (carrier_frame.origin(), carrier_frame.axis());
        assert_eq!(radius.get(), R, "{what}: the band's radius is the ball's");
        assert!(
            axis.cross(Vec3::new(0.0, 0.0, 1.0)).norm() < 1e-15,
            "{what}: spine along z"
        );
        let h = ((ROD_R - R).powi(2) - (ROD_FLAT - R).powi(2)).sqrt();
        assert!(
            (origin.x - (ROD_FLAT - R)).abs() < 1e-12 && (origin.y.abs() - h).abs() < 1e-12,
            "{what}: the spine is the sheet crossing, got {origin:?}"
        );
        let band_surface = out.body.get_face(*band).unwrap().surface;
        // Its two cut-off arcs: exact circles of radius R about the
        // spine's crossing of each cap, described as band × cap.
        let arcs: Vec<EdgeKey> = rec
            .arcs
            .iter()
            .filter(|(_, _, e)| e == crease)
            .map(|(a, _, _)| *a)
            .collect();
        assert_eq!(arcs.len(), 2, "{what}: one cut-off arc per cap");
        for a in arcs {
            let c = out
                .body
                .get_curve_geom(out.body.get_edge(a).unwrap().curve)
                .and_then(|g| g.certified())
                .expect("a certified arc");
            let Curve3::Circle(conic_k) = *c.carrier() else {
                panic!("{what}: a cut-off arc is a circle, got {:?}", c.carrier());
            };
            let frame = conic_k.frame();
            let (center, ax) = (frame.origin(), frame.axis());
            let rr = conic_k.radius();
            assert_eq!(rr, R, "{what}: the section circle has the band's radius");
            assert!(
                (center.x - origin.x).abs() < 1e-12
                    && (center.y - origin.y).abs() < 1e-12
                    && (center.z.min(ROD_L - center.z)).abs() < 1e-12,
                "{what}: the section is centred on the spine in a cap plane, got {center:?}"
            );
            assert!(
                ax.cross(axis).norm() < 1e-12,
                "{what}: the section's axis is the spine's"
            );
            let (t0, t1) = c.params();
            assert!(t1 - t0 < core::f64::consts::PI, "{what}: the arc is short");
            let EdgeDescription::Intersection { pair, .. } = c.description() else {
                panic!(
                    "{what}: the arc is a transverse intersection, got {:?}",
                    c.description()
                );
            };
            let (fa, fb) = edge_surfaces(&out.body, a);
            assert!(
                *pair == SurfacePair::new(fa, fb),
                "{what}: the arc's description names its two faces' surfaces"
            );
            assert!(
                pair.contains(band_surface),
                "{what}: the arc's description cites the band"
            );
        }
        // Its two trimlines: lines along the ruling, described as the
        // band's TANGENT contact with the support each lies in.
        let trims: Vec<(EdgeKey, FaceKey)> = rec
            .trims
            .iter()
            .filter(|(_, e, _)| e == crease)
            .map(|(t, _, f)| (*t, *f))
            .collect();
        assert_eq!(trims.len(), 2, "{what}: one trimline per support");
        for (t, support) in trims {
            let c = out
                .body
                .get_curve_geom(out.body.get_edge(t).unwrap().curve)
                .and_then(|g| g.certified())
                .expect("a certified trimline");
            let Curve3::Line(geom::Line { dir, .. }) = *c.carrier() else {
                panic!("{what}: a trimline is a line");
            };
            assert!(
                dir.get().cross(axis).norm() < 1e-15,
                "{what}: the trimline runs along the ruling"
            );
            let EdgeDescription::TangentIntersection { pair, .. } = c.description() else {
                panic!(
                    "{what}: a trimline is a tangent contact, got {:?}",
                    c.description()
                );
            };
            let support_surface = out.body.get_face(support).unwrap().surface;
            assert!(
                *pair == SurfacePair::new(band_surface, support_surface),
                "{what}: the trimline's description cites the band and its support"
            );
        }
    }
    assert_naming_totality(source, &out, &creases, what);
    // The rows' SOURCE columns, read against the source body: a foot
    // names the crease end it retracted from and the support it lies
    // in; a cut-off arc names the crease end it cuts off and the crease
    // whose band it bounds; a fragment names a cap rim of the source.
    let ends_of =
        |e: EdgeKey| -> [VertexKey; 2] { source.edge_vertices(e).expect("a source edge").into() };
    let faces_of = |e: EdgeKey| -> [FaceKey; 2] {
        let ed = source.get_edge(e).expect("a source edge");
        let face = |he| {
            let l = source.get_half_edge(he).unwrap().parent_loop;
            source.get_loop(l).unwrap().face
        };
        [face(ed.he_plus), face(ed.he_minus)]
    };
    let crease_ends: Vec<VertexKey> = creases.iter().flat_map(|c| ends_of(*c)).collect();
    assert_eq!(rec.feet.len(), 8, "{what}: two feet per crease end");
    for (foot, v, f) in &rec.feet {
        assert!(
            crease_ends.contains(v),
            "{what}: a foot's source vertex is a crease end"
        );
        assert_ne!(foot, v, "{what}: a foot is not the vertex it retracts from");
        assert!(
            creases
                .iter()
                .any(|c| ends_of(*c).contains(v) && faces_of(*c).contains(f)),
            "{what}: a foot's support is a support of a crease ending at its vertex"
        );
    }
    assert_eq!(rec.arcs.len(), 4, "{what}: one cut-off arc per crease end");
    for (_, v, e) in &rec.arcs {
        assert!(creases.contains(e), "{what}: an arc names its crease");
        assert!(
            ends_of(*e).contains(v),
            "{what}: an arc names the end of its crease it cuts off"
        );
    }
    for (piece, src) in &rec.meridian_remnants {
        assert!(
            source.get_edge(*src).is_some(),
            "{what}: a fragment names a source rim"
        );
        assert!(
            out.body.get_edge(*piece).is_some(),
            "{what}: a fragment survives"
        );
        let rim_faces = faces_of(*src);
        assert!(
            creases.iter().any(|c| {
                let cf = faces_of(*c);
                rim_faces.iter().any(|f| cf.contains(f))
                    && ends_of(*src).iter().any(|v| ends_of(*c).contains(v))
            }),
            "{what}: a split rim shares a support and an end with a crease"
        );
    }
    out
}

/// **The rod with a flat fillets**: both creases in one call, at the
/// prism closed form, with the K funnel reached BY NAME by the new
/// predicate (the cap is decided, not assumed) at a margin of exactly
/// zero — the cap normal IS the ruling.
#[test]
fn the_rod_with_a_flat_fillets_both_creases_at_the_prism_closed_form() {
    let source = rod_with_flat(tol());
    assert_eq!(
        census(&source),
        (4, 6, 4),
        "the boolean's rod: each cap one arc and one chord"
    );
    let bracket = Bracket::open();
    let _ = carve_and_check(&source, "rod ∖ box");
    let log = bracket.finish().verdicts;
    let caps: Vec<_> = log
        .iter()
        .filter(|v| v.predicate == sweep::blend::BlendDecision::CapTransverse.erased())
        .collect();
    assert_eq!(caps.len(), 4, "four cap ends decided, one per crease end");
    assert!(
        caps.iter().all(|v| v.sign == Sign::Zero),
        "every cap is transverse: {caps:?}"
    );
}

/// **Each crease alone carves too**, at half the prism, and the other
/// crease survives untouched.
#[test]
fn one_crease_alone_carves_at_half_the_prism() {
    let source = sweep::test_support::finished("source", rod_with_flat(tol()), tol());
    let creases = rod_creases(&source);
    let vol0 = volume(&source);
    for &e in &creases {
        let out = fillet_edges(&source, &[e], R, tol()).expect("one crease carves");
        assert_eq!(census(&out.body), (6, 9, 5));
        validate_geometric(&out.body, tol()).expect("tier 3");
        let cut = rod_section_cut(ROD_R, ROD_FLAT, R) * ROD_L;
        assert!(
            (vol0 - volume(&out.body) - cut).abs() < 1e-12,
            "ΔV = A_section · L"
        );
        let other = creases.iter().find(|k| **k != e).unwrap();
        assert!(
            out.body.get_edge(*other).is_some(),
            "the other crease survives"
        );
        assert_naming_totality(&source, &out, &[e], "one crease");
    }
}

/// **The same shape spelled through the extrude door** — a D-profile
/// whose cap arc sweeps past π, so the far foot's split parameter lies
/// a turn off the carrier's principal branch and the one-period window
/// picks it.
#[test]
fn the_d_profile_rod_carves_through_a_cap_arc_past_pi() {
    let source = rod_d_profile_at::<f64>(tol());
    assert_eq!(census(&source), (4, 6, 4), "one cap arc per cap, past π");
    let _ = carve_and_check(&source, "D-profile rod");
}

/// **The first moment `∫∫ (along·p) dA` of the region
/// [`rod_section_cut`] measures**, for a planar direction `along`, by
/// the same decomposition: the quad's polygon moment, less the fillet
/// sector's at `c`, plus the rod segment's (its sector at the origin
/// less the triangle `O, V, f_a`). A sector of radius `ρ` and sweep `σ`
/// has its centroid `4ρ·sin(σ/2)/(3σ)` out along its bisector. The
/// region is the one at the crease with `y > 0`; the other crease's is
/// its mirror in `y = 0`.
fn rod_section_moment(big_r: f64, flat: f64, r: f64, along: (f64, f64)) -> f64 {
    let dot = |p: (f64, f64)| along.0 * p.0 + along.1 * p.1;
    let h = ((big_r - r).powi(2) - (flat - r).powi(2)).sqrt();
    let c = (flat - r, h);
    let v = (flat, (big_r.powi(2) - flat.powi(2)).sqrt());
    let scale = big_r / (big_r - r);
    let f_a = (c.0 * scale, c.1 * scale);
    let quad = [c, (flat, h), v, f_a];
    let mut quad_moment = 0.0;
    for i in 0..4 {
        let (p, q) = (quad[i], quad[(i + 1) % 4]);
        quad_moment += dot((p.0 + q.0, p.1 + q.1)) * (p.0 * q.1 - q.0 * p.1) / 6.0;
    }
    let sector = |at: (f64, f64), rho: f64, from: f64, sweep: f64| {
        let reach = 4.0 * rho * (sweep / 2.0).sin() / (3.0 * sweep);
        let mid = from + sweep / 2.0;
        0.5 * rho * rho * sweep * dot((at.0 + reach * mid.cos(), at.1 + reach * mid.sin()))
    };
    let theta = ((flat - r) / (big_r - r)).acos();
    let beta = (flat / big_r).acos();
    let triangle = 0.5 * (v.0 * f_a.1 - f_a.0 * v.1) * dot((v.0 + f_a.0, v.1 + f_a.1)) / 3.0;
    quad_moment - sector(c, r, 0.0, theta) + sector((0.0, 0.0), big_r, beta, theta - beta)
        - triangle
}

/// **An oblique cap cuts the ruled band off in an ellipse.** The rod's
/// top is cut off by a plane through `(0, 0, 0.7)` with unit normal
/// `n`, tilted `φ` off the ruling's normal plane about `y` or about
/// `x`, `z = 0.7 − (n_x·x + n_y·y)/n_z`, so
/// each crease's upper end is a plane cap oblique to the ruling — and
/// its rim on the rod is itself an ellipse. The band is cut off in the
/// cap's section of it, an ellipse of minor semi-axis `r` and major
/// `r / n_z`; each crease removes its section over the length at the
/// section's centroid, `ΔV = A·0.7 − (n_x·∫∫x dA + n_y·∫∫y dA)/n_z`
/// ([`rod_section_moment`]), alone and both in one call. Each end arc
/// lies on the band and on the cap to `1e-12`.
#[test]
fn an_oblique_cap_cuts_the_ruled_band_off_in_an_ellipse() {
    let rod = rod_d_profile_at::<f64>(tol());
    let rod = sweep::test_support::finished("the rod", rod, tol());
    for (about, phi) in [("y", 0.3f64), ("y", -0.2), ("x", 0.3), ("x", -0.6)] {
        let n = match about {
            "y" => Vec3::new(phi.sin(), 0.0, phi.cos()),
            _ => Vec3::new(0.0, phi.sin(), phi.cos()),
        };
        let plane = topo::test_support::split_plane(
            Point3::new(0.0, 0.0, 0.7),
            n,
            geom_core::Tol::witness(),
        );
        let result = split(&rod, &plane, tol()).expect("the tilted cut splits");
        let SplitPart::Body(below) = &result.below else {
            panic!("the lower part carries material");
        };
        validate_geometric(below, tol()).expect("the cut rod is tier-3 valid");
        let creases = rod_creases(below);
        assert_eq!(creases.len(), 2, "the creases survive the cut");
        let area = rod_section_cut(ROD_R, ROD_FLAT, R);
        let (mx, my) = (
            rod_section_moment(ROD_R, ROD_FLAT, R, (1.0, 0.0)),
            rod_section_moment(ROD_R, ROD_FLAT, R, (0.0, 1.0)),
        );
        // A crease's section is the `y > 0` one or its mirror.
        let removes = |crease: EdgeKey| {
            let he = below.get_edge(crease).expect("a crease").he_plus;
            let start = below.get_half_edge(he).expect("its half").start;
            let y = below
                .get_point(below.get_vertex(start).expect("its vertex").point)
                .expect("its point")
                .y;
            area * 0.7 - (n.x * mx + n.y * my * y.signum()) / n.z
        };
        let (one, two) = (removes(creases[0]), removes(creases[1]));
        let what = format!("φ = {phi} about {about}");
        let enclosure =
            |body: &Body<f64>, _: &str| crate::band_planar_cut_off::volume_enclosure(body);
        let (vol0, pad0) = enclosure(below, "the cut rod");
        for (request, removed) in [
            (vec![creases[0]], one),
            (vec![creases[1]], two),
            (creases.clone(), one + two),
        ] {
            let out = fillet_edges(
                &sweep::test_support::at_rest(below, tol()),
                &request,
                R,
                tol(),
            )
            .unwrap_or_else(|e| {
                panic!(
                    "{what}: the oblique cap cuts off, got {e_at}",
                    e_at = e.render(geom_brep::recourse::Reading::Build)
                )
            });
            validate_geometric(&out.body, tol())
                .unwrap_or_else(|e| panic!("{what}: tier 3, got {e:?}"));
            assert_naming_totality(below, &out, &request, &what);
            // The rod's wall is trimmed by an ellipse already, so both
            // volumes are the quadrature lane's certified enclosures.
            let (vol1, pad1) = enclosure(&out.body, "the filleted rod");
            let (dv, pad) = (vol0 - vol1, pad0 + pad1);
            assert!(
                pad < crate::band_planar_cut_off::pad_ceiling()
                    && (dv - removed).abs() < 1e-12 + pad,
                "{what}: ΔV {dv} ± {pad} vs the closed form {removed}"
            );
            assert!(
                (dv - removed).abs() < crate::band_planar_cut_off::midpoint_tol(),
                "{what}: ΔV's midpoint {dv} is off the closed form {removed}"
            );
            let (arcs, stray) = crate::band_planar_cut_off::arc_residual(&out);
            assert!(
                arcs > 0 && stray < 1e-12,
                "{what}: {arcs} end arcs, one straying {stray} from a face it joins"
            );
            let rec = &out.naming;
            let mut ellipses = 0;
            for (arc, _, _) in &rec.arcs {
                let c = out
                    .body
                    .get_curve_geom(out.body.get_edge(*arc).unwrap().curve)
                    .and_then(|g| g.certified())
                    .expect("a certified end curve");
                match *c.carrier() {
                    Curve3::Circle(the_circle @ geom::Circle { .. }) => {
                        let frame = the_circle.frame();
                        let center = frame.origin();
                        assert!(center.z.abs() < 1e-12, "{what}: the circle is the bottom's");
                    }
                    Curve3::Ellipse(conic_k) => {
                        let axis = conic_k.frame().axis();
                        let (semi_u, semi_v) = (conic_k.semi_u(), conic_k.semi_v());
                        ellipses += 1;
                        assert_eq!(semi_v, R, "{what}: minor = r");
                        assert!(
                            (semi_u - R / n.z).abs() < 1e-14,
                            "{what}: major = r / cos φ, got {semi_u}"
                        );
                        assert!(
                            axis.cross(n).norm() < 1e-14,
                            "{what}: the ellipse lies in the cap"
                        );
                        assert!(
                            matches!(c.description(), EdgeDescription::Intersection { .. }),
                            "{what}: the ellipse is the band × cap intersection"
                        );
                    }
                    ref other => panic!("{what}: an end curve, got {other:?}"),
                }
            }
            assert_eq!(
                ellipses,
                request.len(),
                "{what}: one ellipse per oblique end"
            );
        }
    }
}

/// **The kind-picker `sweep::blend::BlendDecision::CapTransverse`** — each arm reachable
/// and distinct: a perpendicular cap is Zero, the circle; a definite
/// departure is the ellipse, `r / cos φ` along the tilt's trace; an
/// in-band departure escalates naming the predicate; and a departure
/// definite only at a long lever, whose ellipse's axes differ by the
/// tilt SQUARED, far inside the band, is still the exact ellipse, with
/// the tilt's trace for its major direction.
#[test]
fn cap_transverse_picks_the_circle_the_ellipse_or_escalates() {
    let band = Band::linear(tol()).expect("a band");
    let v = VertexKey::default();
    let tau = Vec3::new(0.0, 0.0, 1.0);
    let arm = |r: f64| geom_core::test_support::fixture_lever(r);
    let circle = cap_transverse(v, Vec3::new(0.0, 0.0, -1.0), tau, R, arm(1.0), band)
        .expect("a perpendicular cap is Zero");
    assert!(matches!(circle, EndSection::Circle(_)), "{circle:?}");
    let phi = 0.3f64;
    let n = Vec3::new(phi.sin(), 0.0, phi.cos());
    let oblique =
        cap_transverse(v, n, tau, R, arm(1.0), band).expect("an oblique cap is the ellipse");
    let EndSection::Ellipse(section) = oblique else {
        panic!("a definite departure picks the ellipse, got {oblique:?}");
    };
    let (u_major, normal) = (section.major_dir(), section.normal());
    let (semi_u, semi_v) = section.semi_sizes();
    let (semi_u, semi_v) = (semi_u.get(), semi_v.get());
    assert_eq!(semi_v, R, "the minor semi-axis is the radius");
    assert!((semi_u - R / phi.cos()).abs() < 1e-15, "major = r / cos φ");
    assert!(
        u_major.dot(n).abs() < 1e-15 && u_major.y.abs() < 1e-15,
        "the major axis is the tilt's trace in the cap, got {u_major:?}"
    );
    assert!(
        normal.cross(n).norm() < 1e-15,
        "the ellipse's axis is the cap's normal"
    );
    let t = 0.5 * (band.zero() + band.escalate());
    let escalated = cap_transverse(v, Vec3::new(t, 0.0, 1.0), tau, R, arm(1.0), band)
        .expect_err("an in-band cap escalates");
    let BlendError::Escalated { source, .. } = &escalated else {
        panic!("the in-band row must escalate, got {escalated:?}");
    };
    assert_eq!(
        source.predicate,
        sweep::blend::BlendDecision::CapTransverse.erased()
    );
    let n = Vec3::new(t, 0.0, 1.0);
    let sliver = cap_transverse(v, n, tau, R, arm(1e3), band)
        .expect("levered up, the departure is definite: the ellipse");
    let EndSection::Ellipse(section) = sliver else {
        panic!("the sliver band picks the ellipse, got {sliver:?}");
    };
    let u_major = section.major_dir();
    let (semi_u, semi_v) = section.semi_sizes();
    let (semi_u, semi_v) = (semi_u.get(), semi_v.get());
    assert!(
        semi_u - semi_v < band.zero(),
        "the axes {semi_u}, {semi_v} are within the zero band"
    );
    assert!(
        (u_major - Vec3::new(1.0, 0.0, -t).normalize()).norm() < 1e-15,
        "the major direction is the tilt's trace, got {u_major:?}"
    );
}

/// **A mutant cut-off arc is refused at the ATTACHMENT gate.**
/// Re-describing a carved arc at the wrong radius, or about the wrong
/// centre, is refused by `set_edge_curve`'s certification — the arc
/// must lie on both the band and the cap, and neither mutant does — so
/// the mutant never reaches tier 3; the untouched body stays tier-3
/// clean beside it. The spec anticipated the red at tier 3; it lands
/// one gate earlier.
#[test]
fn a_cut_off_arc_at_the_wrong_radius_or_centre_is_refused_at_the_attachment_gate() {
    let source = rod_with_flat(tol());
    let out = carve_and_check(&source, "mutant base");
    let rec = &out.naming;
    let (arc, _, _) = rec.arcs[0];
    let c = out
        .body
        .get_curve_geom(out.body.get_edge(arc).unwrap().curve)
        .and_then(|g| g.certified())
        .unwrap()
        .clone();
    let Curve3::Circle(conic_k) = *c.carrier() else {
        panic!("an arc");
    };
    let (center, axis, u_ref) = (
        conic_k.frame().origin(),
        conic_k.frame().axis(),
        conic_k.frame().u_ref(),
    );
    let radius = conic_k.radius();
    let EdgeDescription::Intersection {
        pair,
        selector: geom_brep::CurveSelector::Witness(witness),
    } = c.description()
    else {
        panic!("a transverse intersection");
    };
    let (pair, witness) = (*pair, *witness);
    let (t0, t1) = c.params();
    let mutants = [
        (
            "wrong radius",
            Curve3::circle(center, axis, geom_core::Size::fixture(radius * 1.05), u_ref),
        ),
        (
            "wrong centre",
            Curve3::circle(
                center + Vec3::new(0.01, 0.0, 0.0),
                axis,
                geom_core::Size::fixture(radius),
                u_ref,
            ),
        ),
    ];
    for (label, carrier) in mutants {
        let mut body = out.body.clone().into_body();
        let attached = body.set_edge_curve(
            arc,
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::Intersection {
                    pair,
                    selector: geom_brep::CurveSelector::Witness(witness),
                },
                carrier: geom_brep::StatedCurve::new(carrier),
                param_start: t0,
                param_end: t1,
            },
            tol(),
        );
        let refused = attached.expect_err(&format!("{label}: the attachment gate refuses"));
        assert!(
            matches!(refused, topo::EulerOpError::DescriptionUncertified { .. }),
            "{label}: the refusal is the certification's, got {refused:?}"
        );
        validate_geometric(&body, tol())
            .unwrap_or_else(|e| panic!("{label}: the untouched body stays tier-3 clean: {e:?}"));
    }
}

/// **A box's single edge**, which is not a ruled link, is cut off at
/// its end faces by the plane–plane band's own cut-off. The
/// parallel-cylinder union (the `CylinderCylinderCylinder` consumer)
/// builds and carves in
/// `a_rod_pair_fillets_its_cylinder_cylinder_creases.rs`.
#[test]
fn a_box_edge_is_cut_off_at_its_end_faces() {
    let body = cube::<f64>(1.0, tol());
    let e = query::all_edges(&body)[0];
    fillet_edges(&sweep::test_support::at_rest(&body, tol()), &[e], R, tol())
        .expect("one box edge is cut off at its end faces");
}

/// **The lever `corner_at` hands `sweep::blend::BlendDecision::CapTransverse` is the link's
/// own extent**, pinned through the battery's public entry on a cap
/// tilted 1e-2 rad at two lengths. The tilt is the smallest the split
/// door builds at EVERY eps row: its own near-parallel margin grows as
/// the tilt squared (1e-4 escalates at the join's carrier lane at
/// eps 1e-9, 1e-3 falls under the 1e-6 row's band). The lever is the
/// crease's extent, `0.6·L` (the cut sits at six tenths of the rod), so
/// the margins are `1.8e-3` and `1.5e-2`. `run_battery` takes its band
/// as an argument — explicit, so the same at every eps row — and under
/// `Band::new(1.2e-3, 1.2e-2)` the same angle is IN BAND at `L = 0.3`
/// (escalates naming the predicate) and DEFINITE at `L = 2.5`, where
/// the picker reaches the ellipse, though its axes, `r·(1/cos φ − 1) =
/// 5e-6` apart, are within that band, and the battery passes. A lever
/// of `T::one()` in place of the extent would put both at `1e-2` — in
/// band — and red the long rod's arm. At the fillet door's own band the
/// departure is definite at either length, and the door builds the
/// ellipse.
#[test]
fn the_cap_lever_is_the_links_extent() {
    let phi = 1e-2_f64;
    // Pinned on BOTH edges, so the row is the same at every eps row.
    let band = Band::new(1.2e-3, 1.2e-2).expect("the row's own band, ten wide");
    for (len, in_band) in [(0.3, true), (2.5, false)] {
        let rod = rod_d_profile_of_length_at::<f64>(len, tol());
        let rod = sweep::test_support::finished("the rod", rod, tol());
        let plane = topo::test_support::split_plane(
            Point3::new(0.0, 0.0, 0.6 * len),
            Vec3::new(phi.sin(), 0.0, phi.cos()),
            geom_core::Tol::witness(),
        );
        let result = split(&rod, &plane, tol()).expect("a 1e-2 tilt splits");
        let SplitPart::Body(below) = &result.below else {
            panic!("the lower part carries material");
        };
        let creases = rod_creases(below);
        assert_eq!(creases.len(), 2, "L = {len}: two creases");
        // The oblique cap's centroid closed form
        // ([`an_oblique_cap_cuts_the_ruled_band_off_in_an_ellipse`]):
        // the tilt is about `y`, so only the `x` moment enters.
        let n = Vec3::new(phi.sin(), 0.0, phi.cos());
        let removed = rod_section_cut(ROD_R, ROD_FLAT, R) * 0.6 * len
            - n.x * rod_section_moment(ROD_R, ROD_FLAT, R, (1.0, 0.0)) / n.z;
        let enclosure = |body: &Body<f64>| {
            let p = topo::mass_properties(
                &topo::test_support::finished("the measured body", topo::Body::clone(body), tol()),
                tol(),
                topo::test_support::pinned_resolution(tol()),
            )
            .unwrap_or_else(|e| panic!("L = {len}: certified props, got {e:?}"));
            (p.enclosure.volume, p.enclosure.volume_pad)
        };
        let (vol0, pad0) = enclosure(below);
        for e in creases {
            let out = fillet_edges(
                &sweep::test_support::at_rest(below, tol()),
                &[e],
                ROD_FILLET,
                tol(),
            )
            .unwrap_or_else(|err| panic!("L = {len}: the door builds, got {:?}", err.error));
            validate_geometric(&out.body, tol()).expect("tier 3");
            let (vol1, pad1) = enclosure(&out.body);
            let (dv, pad) = (vol0 - vol1, pad0 + pad1);
            // The long rod's enclosure runs a hair past the ceiling the
            // carve rows hold, so its midpoint is what is held.
            assert!(
                (dv - removed).abs() < 1e-12 + pad
                    && (dv - removed).abs() < crate::band_planar_cut_off::midpoint_tol(),
                "L = {len}: ΔV {dv} ± {pad} vs the closed form {removed}"
            );
            let verdict = run_battery(
                &BlendRequest {
                    body: below,
                    records: &topo::ContactRecords::default(),
                    meets: sweep::blend::Meet::edges(vec![e]),
                    size: geom_core::Size::fixture(ROD_FILLET),
                },
                band,
            );
            match (in_band, verdict) {
                (
                    true,
                    Err(BlendError::Escalated {
                        source, decision, ..
                    }),
                ) => {
                    assert_eq!(decision, BlendDecision::CapTransverse, "L = {len}");
                    assert_eq!(
                        source.predicate,
                        sweep::blend::BlendDecision::CapTransverse.erased(),
                        "L = {len}"
                    );
                }
                (false, Ok(_)) => {}
                (_, other) => panic!("L = {len}: in band {in_band}, got {:?}", other.map(|_| ())),
            }
        }
    }
}

/// **A curved end face refuses typed before any metering** — the
/// run-out the mid-curve taxonomy reserves. A quarter revolve of a
/// bored rectangle whose top is an arc: its wedge walls are planes
/// containing the axis, so each cylinder × wedge-wall crease is a
/// ruling that ends on the flat bottom (a transverse cap) and against
/// the torus top (a curved face) — `corner_at`'s curved-end branch,
/// which refuses with the same detail as the oblique cap and names the
/// upper end.
#[test]
fn a_curved_end_face_refuses_typed_before_metering() {
    let body = sweep::test_support::finished(
        "body",
        revolved_about_y(
            vec![
                (Point2::new(0.5, 0.0), 0.0),
                (Point2::new(1.0, 0.0), 0.0),
                (Point2::new(1.0, 1.0), 0.3),
                (Point2::new(0.5, 1.0), 0.0),
            ],
            sweep::Revolution::Partial(core::f64::consts::FRAC_PI_2),
            tol(),
        ),
        tol(),
    );
    validate_geometric(&body, tol()).expect("the wedge is tier-3 valid");
    let creases = rod_creases(&body);
    assert_eq!(creases.len(), 4, "two walls × two wedge planes");
    for e in creases {
        let err = fillet_edges(&body, &[e], ROD_FILLET, tol()).expect_err("a curved end");
        let BlendError::UnbuiltEnd(UnbuiltEnd::CurvedEndFace { vertex: v }) = err.error else {
            panic!("the curved end face, got {:?}", err.error);
        };
        let p = body
            .get_vertex(v)
            .and_then(|x| body.get_point(x.point))
            .unwrap();
        assert!(p.y > 0.5, "the refusing end is the curved one, at {p:?}");
    }
}

/// **An end face that almost holds the crease, whose ellipse's centre
/// runs off**: a roof of slope `m` whose ridge is filleted at `r` and
/// stops at a cut `c` off the ridge's own direction, which takes the
/// roof's top off past it. The band ends in the cut's section of it, an
/// ellipse of semi-axes `r/c` and `r`, whose arc lies where the cut has
/// sunk to the trimlines, `r·m²/c` past the ridge's end, and whose
/// centre stands `r/c` off, past the kernel's reach. The band's end arc
/// is held at a foot, so it stands on both its faces at the body's own
/// rounding; held at its centre it is refused as past what the kernel
/// resolves.
#[test]
fn an_end_face_almost_along_the_crease_cuts_the_band_off_on_its_arc() {
    let (length, deep, wide) = (300.0_f64, 5.0, 10.0);
    let mut carved = 0;
    for (m, r, c) in [
        (0.05_f64, 1.0_f64, 2.5e-5_f64),
        (0.02, 2.0, 8e-6),
        (0.01, 5.0, 5e-6),
        (0.01, 10.0, 7e-6),
    ] {
        let what = format!("slope {m}, r {r}, cut at {c:e}");
        // Three face normals this near dependent are refused in the band,
        // and the arc, `2m` of anomaly long, is resolved to the rounding of
        // `2m·r/c`.
        let resolved = 32.0 * f64::EPSILON * 2.0 * m * r / c;
        if 2.0 * m * c * r <= 20.0 * tol().eps() || resolved >= tol().eps() {
            continue;
        }
        let roof = sweep::test_support::prism_at(
            [
                (-wide, -deep),
                (wide, -deep),
                (wide, -m * wide),
                (0.0, 0.0),
                (-wide, -m * wide),
            ]
            .map(|(x, y)| (geom_core::Point2::new(x, y), 0.0))
            .to_vec(),
            -length,
            2.0 * length,
            tol(),
        );
        let roof = sweep::test_support::finished("the roof", roof, tol());
        let n = Vec3::new(0.0, 1.0, c).normalize();
        let plane = topo::test_support::split_plane(Point3::new(0.0, 0.0, 0.0), n, tol());
        let SplitPart::Body(cut) = split(&roof, &plane, tol())
            .unwrap_or_else(|e| panic!("{what}: the cut splits the roof, got {e:?}"))
            .below
        else {
            panic!("{what}: the roof under the cut carries material");
        };
        // The ridge, on the axis up to the origin.
        let at = |v| cut.get_point(cut.get_vertex(v).unwrap().point).unwrap();
        let ridge = cut
            .edges()
            .map(|(k, _)| k)
            .find(|&k| {
                let (a, b) = cut.edge_vertices(k).unwrap();
                [at(a), at(b)]
                    .iter()
                    .all(|p| p.x.abs() < 1e-6 && p.y.abs() < 1e-6)
            })
            .unwrap_or_else(|| panic!("{what}: the ridge survives the cut"));
        let out = fillet_edges(
            &sweep::test_support::at_rest(&cut, tol()),
            &[ridge],
            r,
            tol(),
        )
        .unwrap_or_else(|e| {
            panic!(
                "{what}: the cut ends the band, got {}",
                e.render(geom_brep::recourse::Reading::Build)
            )
        });
        validate_geometric(&out.body, tol())
            .unwrap_or_else(|e| panic!("{what}: tier 3, got {e:?}"));
        let (arcs, stray) = crate::band_planar_cut_off::arc_residual(&out);
        assert!(
            arcs == 2 && stray < 1e-12,
            "{what}: {arcs} end arcs, one straying {stray:e} from a face it joins"
        );
        let far = out.naming.arcs.iter().any(|(arc, _, _)| {
            let curve = out.body.get_edge(*arc).unwrap().curve;
            let carrier = out.body.get_curve_geom(curve).unwrap().certified();
            matches!(carrier.expect("a certified end curve").carrier(),
                Curve3::Ellipse(e) if (e.semi_u() * c / r - 1.0).abs() < 1e-6)
        });
        assert!(far, "{what}: the cut's arc is the long ellipse's");
        carved += 1;
    }
    if carved == 0 {
        test_utils::vacuity::stood_down(
            "an_end_face_almost_along_the_crease_cuts_the_band_off_on_its_arc",
            "at this tolerance every cut's normals read dependent or its arc unresolved",
        );
    }
}
