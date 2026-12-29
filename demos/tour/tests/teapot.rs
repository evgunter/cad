//! `demo_tour::teapot`'s tests: each part against its closed form, and
//! the joins against their operands.

#![allow(clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use demo_tour::teapot::*;
use pncad::document::{
    Bodies, Dimension, DocEdit, Evaluation, Formula, FreeValue, Node, Operand, RecipeNodeId,
    VarName, apply,
};
use pncad::geom::{Curve3, Surface};
use pncad::geom_core::{Point3, Tol, Vec3};
use pncad::prelude::{
    CapEnd, EntityKind, NamePat, SegPat, SegTag, Selector, StableName, SurfaceKind,
};
use pncad::select::{face_carrier_kind, face_frame, select};
use pncad::topo::readback::euler_counts;
use pncad::topo::{AtRestBody, ShellRole, WedgeReach, edge_faces};

/// The scene's document without its union, and without the spout where
/// `spout` is false, since the spout is most of what an evaluation costs.
fn parts(spout: bool, tol: Tol) -> Recipe {
    let mut r = build_doc(tol);
    let dropped = [r.teapot, r.spout, r.spout_loft];
    for id in &dropped[..if spout { 1 } else { 3 }] {
        r.doc = apply(&r.doc, &DocEdit::DeleteNode { id: *id }, tol)
            .expect("nothing left reads the node")
            .doc;
    }
    r
}

/// `body`'s volume and area at the tour's printed precision, and the
/// volume's half-width.
fn measured(what: &str, body: &AtRestBody<f64>, tol: Tol) -> (f64, f64, f64) {
    let m = pncad::topo::mass_properties(body, tol, demo_tour::printed())
        .unwrap_or_else(|e| panic!("{what} measures: {e}"))
        .enclosure;
    (m.volume, m.surface_area, m.volume_pad)
}

#[track_caller]
fn close(what: &str, got: f64, want: f64, within: f64) {
    assert!(
        (got - want).abs() <= within,
        "{what}: got {got}, want {want} to {within:e}"
    );
}

/// The faces of `node`'s body whose name matches `seg`.
fn faces(ev: &Evaluation<f64>, node: RecipeNodeId, seg: SegPat) -> Vec<StableName> {
    select(
        ev,
        node,
        &Selector::of(NamePat::of_kind(EntityKind::Face).seg(seg)),
    )
    .expect("a pattern that can match here")
}

/// The volume and the lateral area of the zone between stations `y0` and
/// `y1` of a sphere of radius `r` about `(0, c)`.
fn zone(r: f64, c: f64, y0: f64, y1: f64) -> (f64, f64) {
    let (a, b) = (y0 - c, y1 - c);
    (
        PI * (r * r * (b - a) - (b.powi(3) - a.powi(3)) / 3.0),
        TAU * r * (b - a),
    )
}

/// The volume and the lateral area of a cone frustum.
fn frustum(r0: f64, r1: f64, h: f64) -> (f64, f64) {
    (
        PI * h * (r0 * r0 + r0 * r1 + r1 * r1) / 3.0,
        PI * (r0 + r1) * (r0 - r1).hypot(h),
    )
}

/// The volume and the area inside the solid pot's boundary moved `d`
/// inward: the foot shrinks about the axis and the belly about its
/// centre, so where they meet moves along the meridian.
fn pot_inside(d: f64) -> (f64, f64) {
    let (foot, belly) = (R_FOOT - d, R_BELLY - d);
    let meet = Y_BELLY_C - (belly * belly - foot * foot).sqrt();
    let mouth = Y_MOUTH - d;
    let (v, a) = zone(belly, Y_BELLY_C, meet, mouth);
    let mouth_r2 = belly * belly - (mouth - Y_BELLY_C).powi(2);
    (
        PI * foot * foot * (meet - d) + v,
        PI * foot * foot + TAU * foot * (meet - d) + a + PI * mouth_r2,
    )
}

/// The pot, sealed and opened: the wall and the cavity at their closed
/// forms, one shell once it is open, and the sealed one's cavity kept
/// through STEP.
#[test]
fn the_pot_is_a_wall_about_a_cavity_and_opens_at_its_mouth() {
    let tol = Tol::witness();
    let mut r = parts(false, tol);
    let wall = Formula::literal(WALL, Dimension::Length).expect("a length");
    let sealed = insert(
        &mut r.doc,
        Node::shell(Operand::output(r.solid_pot, 0), wall, Vec::new()),
        tol,
    );
    let ev = &eval(&r.doc, tol);

    let mouth = mouth(&r.doc, r.solid_pot, tol);
    assert_eq!(
        face_carrier_kind(ev, r.solid_pot, &mouth),
        Ok(SurfaceKind::Plane)
    );
    let at = face_frame(ev, r.solid_pot, &mouth).expect("the mouth's frame");
    close("the mouth's station", at.origin.y, Y_MOUTH, 1e-15);

    let ((v_out, a_out), (v_in, a_in)) = (pot_inside(0.0), pot_inside(WALL));
    let sealed_body = body_at(ev, sealed, tol);
    let (v, a, _) = measured("the sealed pot", &sealed_body, tol);
    close("the sealed pot's volume", v, v_out - v_in, 1e-12 * v);
    close("the sealed pot's area", a, a_out + a_in, 1e-12 * a);
    let shells = pncad::topo::classify_shells(&sealed_body, tol).expect("the shells classify");
    let voids: Vec<_> = shells
        .iter()
        .filter(|s| s.role == ShellRole::Void)
        .collect();
    assert_eq!((shells.len(), voids.len()), (2, 1), "one wall, one cavity");
    close(
        "the cavity's volume, negative by its orientation",
        voids[0].enclosure.volume,
        -v_in,
        1e-12 * v_in,
    );
    let step = demo_tour::node_step("sealed_pot", ev, sealed, tol);
    assert_eq!(
        demo_tour::read_back("sealed_pot", &step, &sealed_body, tol).voids,
        1
    );

    // Opened, the wall over the cavity's mouth is gone.
    let pot = body_at(ev, r.pot, tol);
    let counts = euler_counts(&pot);
    assert_eq!((counts.s, counts.r, counts.h()), (1, 1, Ok(0)));
    assert_eq!(faces(ev, r.pot, SegPat::tag(SegTag::Rim)).len(), 1);
    let (lifted, _) = zone(R_BELLY - WALL, Y_BELLY_C, Y_MOUTH - WALL, Y_MOUTH);
    let (v, _, _) = measured("the pot", &pot, tol);
    close("the pot's volume", v, v_out - v_in - lifted, 1e-12 * v);
}

/// The lid at its closed form before its rims are rolled, and each roll
/// the torus whose tube is a ball resting on the rim's two walls.
#[test]
fn the_lid_rolls_its_three_rims() {
    let tol = Tol::witness();
    let r = parts(false, tol);
    let ev = &eval(&r.doc, tol);

    let dome_r = (R_NECK).hypot(Y_FLANGE - DOME_C);
    let skirt = frustum(R_FLANGE, R_NECK, Y_FLANGE - LID_BASE);
    let dome = zone(dome_r, DOME_C, Y_FLANGE, Y_KNOB);
    let knob_h = Y_TOP - Y_KNOB;
    let sharp = body_at(ev, r.sharp_lid, tol);
    let (v_sharp, a, _) = measured("the sharp lid", &sharp, tol);
    let v_want = skirt.0 + dome.0 + PI * R_KNOB * R_KNOB * knob_h;
    let a_want =
        skirt.1 + dome.1 + TAU * R_KNOB * knob_h + PI * (R_KNOB * R_KNOB + R_FLANGE * R_FLANGE);
    close("the sharp lid's volume", v_sharp, v_want, 1e-12 * v_want);
    close("the sharp lid's area", a, a_want, 1e-12 * a_want);

    // The ball's centre is where the two walls moved `ROLL` inward meet.
    // The skirt's line, moved, is `from + t * along`.
    let lean = (R_FLANGE - R_NECK).atan2(Y_FLANGE - LID_BASE);
    let (sin, cos) = lean.sin_cos();
    let from = (R_FLANGE - ROLL * cos, LID_BASE - ROLL * sin);
    let on_skirt = |t: f64| (from.0 - t * sin, from.1 + t * cos);
    let flange = on_skirt(ROLL * (1.0 + sin) / cos);
    let (x, y) = (from.0, from.1 - DOME_C);
    let b = y * cos - x * sin;
    let foot = on_skirt(-b + (b * b - x * x - y * y + (dome_r - ROLL).powi(2)).sqrt());
    let mut want = [flange, foot, (R_KNOB - ROLL, Y_TOP - ROLL)];
    want.sort_by(|a, b| a.1.total_cmp(&b.1));

    let lid = body_at(ev, r.lid, tol);
    let mut got: Vec<_> = lid
        .faces()
        .filter_map(|(f, _)| match lid.face_surface(f) {
            Ok(Surface::Torus { frame, ring }) => {
                let o = frame.origin();
                close("a roll is about the lid's axis", o.x.hypot(o.z), 0.0, 1e-12);
                close("a roll's radius", ring.minor_radius(), ROLL, 1e-12);
                Some((ring.major_radius(), o.y))
            }
            _ => None,
        })
        .collect();
    got.sort_by(|a, b| a.1.total_cmp(&b.1));
    assert_eq!(got.len(), 3, "three rims, three rolls: {got:?}");
    for (got, want) in got.iter().zip(want) {
        close("a ball centre's radius", got.0, want.0, 1e-12);
        close("a ball centre's station", got.1, want.1, 1e-12);
    }
    let (v, _, _) = measured("the lid", &lid, tol);
    let corners = TAU * ROLL * ROLL * (R_KNOB + R_FLANGE + R_NECK);
    assert!(
        v < v_sharp && v > v_sharp - corners,
        "each roll takes less than its rim's corner square: {v} from {v_sharp}"
    );
}

/// The point of the spout's spine turned `a` round its arc, in the pot's
/// space, and the spine's direction there.
fn on_spine(a: f64) -> (Point3<f64>, Vec3<f64>) {
    let arc = SPOUT_LEN / SPOUT_BEND;
    let side = Vec3::new(SPOUT_DIR.y, -SPOUT_DIR.x, 0.0);
    (
        SPOUT_ROOT + side * (arc * (1.0 - a.cos())) + SPOUT_DIR * (arc * a.sin()),
        side * a.sin() + SPOUT_DIR * a.cos(),
    )
}

/// Holds the spout's two caps to the spine's ends.
fn the_spout_stands_on_its_spine(r: &Recipe, ev: &Evaluation<f64>, bend: f64) {
    for (end, a) in [(CapEnd::Start, 0.0), (CapEnd::End, bend)] {
        let cap = faces(ev, r.spout_loft, SegPat::tag(SegTag::Cap).side(end));
        let [cap] = &cap[..] else {
            panic!("a loft has one {end:?} cap: {cap:?}");
        };
        let frame = face_frame(ev, r.spout, cap).expect("the placed cap's frame");
        let (at, along) = on_spine(a);
        let what = format!("bent {bend}, the {end:?} cap");
        close(&what, (frame.origin - at).norm(), 0.0, 1e-15);
        close(&what, frame.axis.cross(along).norm(), 0.0, 1e-14);
    }
}

/// The spout stands on its spine at its own bend and at another one: one
/// edit of `spout_bend` moves every section.
#[test]
fn one_edit_bends_the_spout() {
    let tol = Tol::witness();
    let r = parts(true, tol);
    the_spout_stands_on_its_spine(&r, &eval(&r.doc, tol), SPOUT_BEND);
    let bend = PI / 3.0;
    let edit = DocEdit::SetVarValue {
        var: VarName::from_static("spout_bend").into(),
        value: FreeValue::Continuous(bend),
    };
    let bent = apply(&r.doc, &edit, tol).expect("the bend is edited").doc;
    the_spout_stands_on_its_spine(&r, &eval(&bent, tol), bend);
}

/// The kernel's enclosure of the spout's volume holds the volume read
/// off its own walls by a dense quadrature, and that is the straightened
/// spout's to the loft's fit.
///
/// Bending a tube about a spine through its sections' centroids changes
/// no volume, so the straight spout is a cone frustum less its bore. The
/// loft's walls are cubic between sections, and miss the bent tube.
#[test]
fn the_spout_holds_its_walls_volume() {
    let tol = Tol::witness();
    let r = parts(true, tol);
    let ev = &eval(&r.doc, tol);

    let spout = body_at(ev, r.spout, tol);

    let annulus = |r: f64| PI * r * r * (1.0 - SPOUT_BORE * SPOUT_BORE);
    let cap = |[x, y, z]: [f64; 3], _: [f64; 3]| {
        let from_root = (Point3::new(x, y, z) - SPOUT_ROOT).norm();
        annulus(if from_root < SPOUT_LEN / 2.0 {
            SPOUT_R0
        } else {
            SPOUT_R1
        })
    };
    // Two reference points agree where the shell the rule walks is closed.
    let walls = |order| {
        let about = [[0.0; 3], [0.3, 0.5, -0.4]];
        let m = demo_tour::patch_quadrature::measure(&spout, order, &about, cap);
        let v = &m.volume;
        close("the volume about another point", v[1], v[0], 1e-9 * v[0]);
        (v[0], m.area)
    };
    let ((v_coarse, a_coarse), (own, own_area)) = (walls(12), walls(24));

    let m = pncad::topo::validate_geometric_certificate(&spout, tol)
        .expect("tier 3")
        .measure(demo_tour::printed())
        .expect("the spout measures")
        .enclosure;
    close(
        "the spout's volume, against its own walls'",
        own,
        m.volume,
        m.volume_pad + (own - v_coarse).abs(),
    );
    close(
        "the spout's area, against its own walls'",
        own_area,
        m.surface_area,
        m.area_pad + (own_area - a_coarse).abs(),
    );
    assert!(
        m.volume_pad < 1e-3 * own,
        "the volume's enclosure is narrow: ± {:e} of {own}",
        m.volume_pad
    );

    // A cubic spline over steps `h` misses a circle by `5/384 h^4` of its
    // radius, and a section's area by twice that.
    let straight = frustum(SPOUT_R0, SPOUT_R1, SPOUT_LEN).0 * (1.0 - SPOUT_BORE * SPOUT_BORE);
    let fit = 2.0 * 5.0 / 384.0 * (SPOUT_BEND / f64::from(SPOUT_STEPS)).powi(4);
    close("the spout, straightened", own, straight, fit * straight);
}

/// How far a handle root's end is from filling the pot's wall at the
/// point `u` out from the handle's axis and `w` out of its plane: the
/// angle about that axis where the point passes under the belly, short
/// of the end's.
fn root_depth(u: f64, w: f64) -> f64 {
    FRAC_PI_2 + HANDLE_OVER - (-(u * u + w * w) / (2.0 * R_BELLY * u)).acos()
}

/// The volume the handle's two roots share with the pot: at each point
/// of the tube's section, the arc from the belly's outside to the root's
/// end. The section is summed by midpoints.
fn handle_overlap() -> f64 {
    const N: u32 = 2000;
    const M: u32 = 64;
    let (dr, dphi) = (HANDLE_TUBE / f64::from(N), TAU / f64::from(M));
    let mut sum = 0.0;
    for i in 0..N {
        let rho = (f64::from(i) + 0.5) * dr;
        for j in 0..M {
            let (sin, cos) = (f64::from(j) * dphi).sin_cos();
            let u = HANDLE_R + rho * cos;
            sum += u * root_depth(u, rho * sin) * rho;
        }
    }
    2.0 * sum * dr * dphi
}

/// The handle at its closed form, each root wholly inside the pot's
/// wall: its end under the belly's outside all over, and no point of it
/// in the cavity.
#[test]
fn the_handles_roots_end_inside_the_wall() {
    let tol = Tol::witness();
    let r = parts(false, tol);
    let ev = &eval(&r.doc, tol);

    let sweep = PI + 2.0 * HANDLE_OVER;
    let (v, a, _) = measured("the handle", &body_at(ev, r.handle, tol), tol);
    let disc = PI * HANDLE_TUBE * HANDLE_TUBE;
    let v_want = disc * sweep * HANDLE_R;
    let a_want = TAU * HANDLE_TUBE * sweep * HANDLE_R + 2.0 * disc;
    close("the handle's volume", v, v_want, 1e-12 * v_want);
    close("the handle's area", a, a_want, 1e-12 * a_want);

    for i in 0..=256 {
        let phi = TAU * f64::from(i) / 256.0;
        let (u, w) = (HANDLE_R + HANDLE_TUBE * phi.cos(), HANDLE_TUBE * phi.sin());
        assert!(root_depth(u, w) > 0.0, "the root's end stands out at {phi}");
        // The end is the part of the handle nearest the belly's centre.
        let end = (FRAC_PI_2 + HANDLE_OVER).cos();
        let from_centre = (R_BELLY * R_BELLY + 2.0 * R_BELLY * u * end + u * u + w * w).sqrt();
        assert!(
            from_centre > R_BELLY - WALL,
            "the root reaches the cavity at {phi}"
        );
    }
}

/// The farthest of `stations` from the points of `carrier` at 4001
/// even steps over `(t0, t1)`: never under the stations' distance
/// from that piece of the curve, and within the steps' sag of it.
fn sampled_run(carrier: &Curve3<f64>, (t0, t1): (f64, f64), stations: &[Point3<f64>]) -> f64 {
    let points: Vec<Point3<f64>> = (0..=4000)
        .map(|i| carrier.eval(t0 + (t1 - t0) * f64::from(i) / 4000.0))
        .collect();
    stations
        .iter()
        .map(|&s| {
            points
                .iter()
                .map(|&q| (s - q).norm())
                .fold(f64::INFINITY, f64::min)
        })
        .fold(0.0, f64::max)
}

/// Each run of the spout's walls from a seam that the pot's wall cut
/// short is read off the seam's whole curve, and not off the piece that
/// is left: at most what the walls' stations show sampled against the
/// whole curve, and at least 98 hundredths of it. In 8 of the 32 runs
/// the piece alone reads over a twentieth more.
///
/// A seam is cut short by a length. The join's section curves end within
/// a rounding of their domains, and are not counted.
#[test]
fn the_spouts_seams_run_from_their_whole_curves() {
    let tol = Tol::witness();
    let mut r = parts(true, tol);
    let members = Bodies::spelled(vec![r.pot.into(), r.spout.into()]);
    let joined = insert(&mut r.doc, Node::Union { members }, tol);
    let joined = body_at(&eval(&r.doc, tol), joined, tol);
    let geometric = pncad::topo::geometric(&joined, tol).expect("tier 3");
    let (mut short, mut over) = (0, 0);
    let body = geometric.body();
    let wedges = WedgeReach::for_runs(body);
    for (edge, record) in body.edges() {
        let curve = body.get_curve_geom(record.curve).expect("the edge's curve");
        let curve = curve.certified().expect("no null edge at rest");
        let (carrier, span) = (curve.carrier(), curve.params());
        let Curve3::Nurbs(spline) = carrier else {
            continue;
        };
        let domain = spline.domain();
        let cut = [(domain.0, span.0), (span.1, domain.1)]
            .into_iter()
            .any(|(a, b)| (carrier.eval(b) - carrier.eval(a)).norm() > 1e-6);
        if !cut {
            continue;
        }
        let faces = edge_faces(body, edge);
        for (face, run) in faces
            .into_iter()
            .zip(wedges.runs_from_edge(faces, carrier, span))
        {
            short += 1;
            let stations = wedges.stations_of(face);
            let whole = sampled_run(carrier, domain, &stations);
            let piece = sampled_run(carrier, span, &stations);
            if piece > 1.05 * whole {
                over += 1;
            }
            let run = run.length();
            assert!(
                (0.98 * whole..=whole).contains(&run),
                "a seam over {span:?} of {domain:?}: run {run}, sampled {whole}, the piece \
                 alone {piece}"
            );
        }
    }
    assert_eq!(
        (short, over),
        (32, 8),
        "runs from a seam cut short, and those its piece alone over-reads"
    );
}

/// The pot joins its handle, its spout in either order, and both at
/// once. Every join is one solid whose mesh is closed and wound, and
/// their volumes are their operands' less what those share.
#[test]
fn the_pot_joins_its_spout_and_its_handle() {
    let tol = Tol::witness();
    let mut r = build_doc(tol);
    let [with_handle, with_spout, spout_first] =
        [[r.pot, r.handle], [r.pot, r.spout], [r.spout, r.pot]].map(|pair| {
            let members = Bodies::spelled(pair.map(Into::into).into());
            insert(&mut r.doc, Node::Union { members }, tol)
        });
    let ev = eval(&r.doc, tol);
    let volume = |what: &str, node| {
        let (v, _, pad) = measured(what, &body_at(&ev, node, tol), tol);
        (v, pad)
    };
    let joined = |what: &str, node, handles| {
        let body = body_at(&ev, node, tol);
        pncad::topo::validate_geometric(&body, tol)
            .unwrap_or_else(|e| panic!("{what}: tier 3: {e:?}"));
        let counts = euler_counts(&body);
        assert_eq!(
            (body.solids().count(), counts.s, counts.h()),
            (1, 1, Ok(handles)),
            "{what}: solids, shells and genus"
        );
        let mesh = pncad::mesh::tessellate(&body, DELTA, tol)
            .unwrap_or_else(|e| panic!("{what} meshes: {e:?}"));
        pncad::mesh::validate::check_mesh(&mesh)
            .unwrap_or_else(|e| panic!("{what}: its mesh is closed: {e:?}"));
        pncad::mesh::validate::check_winding(&mesh)
            .unwrap_or_else(|e| panic!("{what}: its mesh is wound: {e:?}"));
        volume(what, node)
    };

    let (pot, _) = volume("the pot", r.pot);
    let (handle, _) = volume("the handle", r.handle);
    let (spout, _) = volume("the spout", r.spout);

    let (v, pad) = joined("pot ∪ handle", with_handle, 1);
    let want = pot + handle - handle_overlap();
    close("pot ∪ handle", v, want, pad + 1e-11 * want);

    let (s, s_pad) = joined("pot ∪ spout", with_spout, 0);
    assert!(
        s > pot.max(spout) && s < pot + spout,
        "the spout's root is inside the belly: {s} from {pot} and {spout}"
    );
    let (t, t_pad) = joined("spout ∪ pot", spout_first, 0);
    close("the spout first", t, s, s_pad + t_pad);

    // The spout and the handle do not meet, so the two joins add.
    let (all, all_pad) = joined("the teapot", r.teapot, 1);
    close(
        "the teapot",
        all,
        v + s - pot,
        all_pad + pad + s_pad + 1e-12 * all,
    );
}
