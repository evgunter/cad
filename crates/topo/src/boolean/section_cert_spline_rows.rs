//! **The section certificate's spline × plane rows**: the classifier
//! through the march door (C3's whole reading, read as components) and
//! the per-pair rule over what it lists. The op-level rows are
//! `crates/sweep/tests/germ_interior_oval.rs` and
//! `crates/sweep/tests/nurbs_plane_guard.rs`.
//!
//! Every row names the mutant that turns it red.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::search_kit::band;
use super::section_cert_rows::{IN, OUT, at, p, plane, v};
use super::*;
use crate::boolean::section_cert::SectionCertRead;
use geom::Surface;
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3};

/// The section through the march door, over a reach the spline arm
/// does not read.
fn read(f: &Surface<f64>, g: &Surface<f64>) -> Section<f64> {
    classify(
        f,
        g,
        &geom_brep::Reach::Ball(geom_brep::ExtentBall::fixture(p(0.0, 0.0, 0.0), 1.0)),
        None,
        Some(geom_brep::SsiLane::marched()),
        band(),
    )
}

/// A biquadratic over `[0, 1]²` whose height is `z(i, j)` at control
/// point `(i, j)`.
fn net(z: &dyn Fn(usize, usize) -> f64) -> Surface<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control = (0..9)
        .map(|n| {
            let (i, j) = (n / 3, n % 3);
            #[allow(clippy::cast_precision_loss)]
            p(0.5 * i as f64, 0.5 * j as f64, z(i, j))
        })
        .collect();
    Surface::Nurbs(std::sync::Arc::new(
        geom::NurbsSurface::new(k.clone(), k, control, vec![1.0; 9]).unwrap(),
    ))
}

/// The dome `z = −(x − ½)² − (y − ½)²`, its top `z = 0` at the centre.
fn dome() -> Surface<f64> {
    let g = [-0.25, 0.25, -0.25];
    net(&|i, j| g[i] + g[j])
}

/// The horizontal plane at height `h`.
fn level(h: f64) -> Surface<f64> {
    plane(p(0.5, 0.5, h), v(0.0, 0.0, 1.0))
}

/// The one component of a section of one.
fn lone(s: &Section<f64>) -> Component<f64> {
    match s {
        Section::Components { parts, .. } if parts.len() == 1 => parts[0],
        other => panic!("not one component: {other:?}"),
    }
}

/// The witness's distance from the dome's section at height `h`, the
/// circle of radius `√−h` about `(½, ½, h)`.
fn off_the_circle(w: Point3<f64>, h: f64) -> f64 {
    let r = ((w.x - 0.5).powi(2) + (w.y - 0.5).powi(2)).sqrt();
    ((r - (-h).sqrt()).powi(2) + (w.z - h).powi(2)).sqrt()
}

/// **A loop inside a plane and a wall is never cleared, and its witness
/// is placed on the band widened by its pad.** The dome cut at
/// `z = −0.1` meets the plane in the circle of radius `√0.1` about the
/// centre, inside the wall's rectangle: one closed component, reaching
/// no chart boundary, its witness within its pad of the circle and
/// that pad a few bands, not the wall's size. With no event its
/// witness decides it: `In` both faces is R-loop, no verdict is R-undec,
/// and it clears only `Out` of a face (W3); with an event it is the lone
/// evented component (W4). Against a face whose edge stands `d` from the
/// witness, past the band by one and a half pads, inside the band the
/// rule pads by twice the pad, the placement reads the witness on the
/// edge, so it does not clear. The same plane stored with its origin a
/// kilometre off reads the same loop.
///
/// Red against the boundary clause read true for a closed loop (every
/// verdict clears as `Reaches`); against the pad dropped between the
/// section and the placement (the component's or the rule's hand-off;
/// the boolean's own widening is
/// `nurbs_plane_guard::a_spline_witness_by_an_edge_is_placed_on_the_widened_band`);
/// against the rule padding by one pad rather than two; against a pad
/// that does not scale with the band (a tube's rung); and against the
/// plane read at its stored origin rather than its pivot (at ε 1e-12,
/// where the kilometre's reach no longer settles). One reading of each
/// plane serves every assertion: a loop's accounting is the expensive
/// one.
#[test]
fn a_loop_inside_a_plane_and_a_wall_is_never_cleared() {
    let s = read(&level(-0.1), &dome());
    let c = lone(&s);
    assert!(c.reaches.is_none(), "a loop reaches no side: {c:?}");
    let w = c.witness.expect("a loop carries a witness");
    let off = off_the_circle(w, -0.1);
    assert!(
        off <= c.pad && c.pad <= 1e3 * band().zero(),
        "the witness stands {off:e} off the circle, within its pad {:e}, a few bands of {:e}",
        c.pad,
        band().zero()
    );
    let rule = |evented, place| certify_section_pair(&s, evented, band(), |_| Sheet::Not, place);
    assert_eq!(rule(false, at(IN, IN)), Err(Refusal::Loop), "in both");
    assert_eq!(
        rule(false, at(None, None)),
        Err(Refusal::Undecided),
        "placed nowhere"
    );
    assert_eq!(
        rule(false, at(IN, OUT)),
        Ok(vec![Cleared::Out(Side::G)]),
        "out of G"
    );
    assert_eq!(
        rule(true, at(IN, IN)),
        Ok(vec![Cleared::LoneEvented]),
        "evented"
    );
    // The rule pads the band by twice the pad ([`Component::pad`]): an
    // edge one and a half pads past the band's zero reads the witness on
    // it, where a band padded by one pad would not.
    let d = band().zero() + 1.5 * c.pad;
    assert!(
        band().zero() + c.pad < d && d < band().zero() + 2.0 * c.pad,
        "the edge {d:e} stands between one pad and two past the band: {:e}",
        c.pad
    );
    let edge = |_, wide: Band| [if d > wide.zero() { OUT } else { None }, IN];
    assert_eq!(
        certify_section_pair(&s, false, band(), |_| Sheet::Not, edge),
        Err(Refusal::Undecided),
        "a witness inside its pad of an edge does not clear"
    );
    let far = read(&plane(p(1000.0, 1000.0, -0.1), v(0.0, 0.0, 1.0)), &dome());
    assert_eq!(
        certify_section_pair(&far, false, band(), |_| Sheet::Not, at(IN, IN)),
        Err(Refusal::Loop),
        "the plane stored a kilometre off reads the same loop: {far:?}"
    );
}

/// **A spline witness stands within its pad of the section**, at
/// other heights of the dome's cut: a wider and a narrower circle. Red
/// against a pad that under-states the bracket (the certificate's
/// sup bound alone).
#[test]
fn a_spline_witness_stands_within_its_residual_of_the_section() {
    for h in [-0.2, -0.03] {
        let c = lone(&read(&level(h), &dome()));
        let off = off_the_circle(c.witness.expect("a loop carries a witness"), h);
        assert!(
            off <= c.pad,
            "h {h}: the witness stands {off:e} off, past its pad {:e}",
            c.pad
        );
    }
}

/// **A loop hugging the wall's sides is a loop.** The dome cut just
/// above its rim's lowest points, `d` inside all four sides: one closed
/// component, reaching no side. Red against a loop read as reaching the
/// boundary because it comes near it.
#[test]
fn a_loop_hugging_the_walls_sides_is_a_loop() {
    for d in [1e-3, 1e-5, 1e-7] {
        let s = read(&level(-(0.5 - d) * (0.5 - d)), &dome());
        let c = lone(&s);
        assert!(
            c.reaches.is_none(),
            "d {d:e}: a loop reads as reaching: {s:?}"
        );
        assert_eq!(
            certify_section_pair(&s, false, band(), |_| Sheet::Not, at(None, None)),
            Err(Refusal::Undecided),
            "d {d:e}: a loop placed nowhere is not cleared"
        );
    }
}

/// A hill near `u = 0.2` (control columns 1, 2, rows 2–4 at height 1)
/// and the wall's `u = 1` column raised to 1, everything else 0: at
/// `z = ½` the plane meets it in one closed loop round the hill and one
/// open branch near the raised side, on disjoint supports.
fn hill_and_ramp() -> Surface<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.2, 0.4, 0.6, 0.8, 1.0, 1.0, 1.0], 2).unwrap();
    let control = (0..49)
        .map(|n| {
            let (i, j) = (n / 7, n % 7);
            let hill = (1..=2).contains(&i) && (2..=4).contains(&j);
            let z = if hill || i == 6 { 1.0 } else { 0.0 };
            #[allow(clippy::cast_precision_loss)]
            p(i as f64 / 6.0, j as f64 / 6.0, z)
        })
        .collect();
    Surface::Nurbs(std::sync::Arc::new(
        geom::NurbsSurface::new(k.clone(), k, control, vec![1.0; 49]).unwrap(),
    ))
}

/// **A loop beside an open branch is not cleared by an event on the
/// pair.** The event may lie on the open branch, so W4 must not read the
/// loop as the lone component: the count holds the open branch. Red
/// against `single` counting closed components alone (the loop clears
/// `LoneEvented`).
#[test]
fn a_loop_beside_an_open_branch_is_not_cleared_by_an_event() {
    let s = read(&level(0.5), &hill_and_ramp());
    let Section::Components { parts, single } = &s else {
        panic!("components: {s:?}")
    };
    let loops = parts.iter().filter(|c| c.reaches.is_none()).count();
    let open = parts.iter().filter(|c| c.reaches == Some(Side::G)).count();
    assert_eq!((loops, open, *single), (1, 1, false), "{s:?}");
    assert_eq!(
        certify_section_pair(&s, true, band(), |_| Sheet::Not, at(IN, IN)),
        Err(Refusal::Undecided),
        "an evented pair with a loop beside an open branch"
    );
}

/// A tube about the `z` axis, `z ∈ [0, 1]`: its `u` row a quadratic
/// closed on itself at the corner `(1, −1)` where `closed`, or stopping
/// short of it, linear in `v` along the axis.
pub(in crate::boolean) fn tube(closed: bool) -> Surface<f64> {
    let ku =
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0, 1.0, 1.0], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let last = if closed { (1.0, -1.0) } else { (1.0, -0.5) };
    let ring = [(1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), last];
    let control = ring
        .iter()
        .flat_map(|&(x, y)| [p(x, y, 0.0), p(x, y, 1.0)])
        .collect();
    Surface::Nurbs(std::sync::Arc::new(
        geom::NurbsSurface::new(ku, kv, control, vec![1.0; 10]).unwrap(),
    ))
}

/// **A branch across a closed channel's seam is not cleared by reaching
/// it.** A plane square to the tube's axis meets it in one branch from
/// one `u` side of its chart to the other: the sweep proves it open,
/// ending on the `u` sides, and read whole it is that one branch. Where the `u` row closes on
/// itself those sides are a seam a face may lie across with no edge on
/// it, so W1′ does not clear the branch and, placed nowhere, it refuses
/// undecided; where the row stops short they are the wall's boundary,
/// and it clears. Red against W1′ read of the kind (the seam's branch
/// clears), and against the sweep's verdict read as clearing whatever
/// sides it ends on (the seam's clears with no whole reading).
#[test]
fn a_branch_across_a_closed_channels_seam_is_not_cleared_by_reaching_it() {
    for (closed, want) in [
        (true, Err(Refusal::Undecided)),
        (false, Ok(vec![Cleared::Reaches(Side::G)])),
    ] {
        let s = read(&level(0.5), &tube(closed));
        let built = geom_brep::pair_section(
            &level(0.5),
            &tube(closed),
            None,
            Some(geom_brep::SsiLane::marched()),
            band(),
        );
        let Ok(geom_brep::SectionRead::Built(built)) = built else {
            panic!("closed {closed}: the section is read: {built:?}")
        };
        assert!(
            matches!(
                built.components(),
                geom_brep::Components::Reaching(reached)
                    if reached.rims()[1].sides().all(|s| s.fixed == geom_brep::ChartAxis::U)
            ),
            "closed {closed}: the sweep's verdict, open ends on the u sides: {built:?}"
        );
        let built = built
            .read_whole(Some(geom_brep::SsiLane::marched()), band())
            .expect("the tube reads whole");
        assert!(
            matches!(
                built.components(),
                geom_brep::Components::Counted(c) if c.len() == 1 && matches!(
                    c[0].shape,
                    geom_brep::ComponentShape::Open { ends: geom_brep::ComponentEnds { rims: [_, r], .. } }
                        if r.sides().count() == 2
                            && r.sides().all(|s| s.fixed == geom_brep::ChartAxis::U)
                )
            ),
            "closed {closed}: one branch from one u side to the other: {built:?}"
        );
        assert_eq!(
            certify_section_pair(&s, false, band(), |_| Sheet::Not, at(None, None)),
            want,
            "closed {closed}: {s:?}"
        );
    }
}

/// **A plane cutting a wall in one open branch is cleared.** The ramp
/// `z = x` cut at `z = 0.4` meets the plane in the line `x = 0.4` from
/// one side of the rectangle to the other: one component reaching the
/// wall's chart boundary, which clears it whatever its witness places
/// (W1′), on the wall's side in either order. Red against the open
/// branch read as a loop (its witness places nothing: R-undec).
#[test]
fn a_plane_cutting_a_wall_in_one_open_branch_is_cleared() {
    let ramp = net(&|i, _| 0.5 * f64::from(u8::try_from(i).unwrap()));
    for (f, g, side) in [
        (level(0.4), ramp.clone(), Side::G),
        (ramp.clone(), level(0.4), Side::F),
    ] {
        let s = read(&f, &g);
        assert_eq!(lone(&s).reaches, Some(side), "{s:?}");
        assert_eq!(
            certify_section_pair(&s, false, band(), |_| Sheet::Not, at(IN, IN)),
            Ok(vec![Cleared::Reaches(side)])
        );
    }
}

/// **A plane on a wall's side is cleared.** The plane `z = 0` holds the
/// bottom row of the wall `z = y` rising from it: the boundary pass
/// reports a `Side` region there, the one component, which reaches the
/// wall's chart boundary and clears (W1′). Red against the region
/// listed as a loop (it carries no witness: R-undec).
#[test]
fn a_plane_on_a_walls_side_is_cleared() {
    let rise = net(&|_, j| 0.5 * f64::from(u8::try_from(j).unwrap()));
    let s = read(&level(0.0), &rise);
    let c = lone(&s);
    assert!(
        c.reaches == Some(Side::G) && c.witness.is_none(),
        "a region: {s:?}"
    );
    assert_eq!(
        certify_section_pair(&s, false, band(), |_| Sheet::Not, at(None, None)),
        Ok(vec![Cleared::Reaches(Side::G)])
    );
}

/// **A graze is refused by name, before any sweep.** The trough
/// `z = (x − ½)² − y/2` cut at `z = 0` meets the plane in
/// `y = 2(x − ½)²`, which touches the rectangle's side `y = 0` at
/// `x = ½` while the surfaces cross. The boundary pass, the
/// classification's second stage, refuses the graze, and the guard reads
/// it as a tangency, named by the row that decided it; the regularity
/// sweep, which would prove the section loop-free, is never asked. Red
/// against the pass run only behind the sweep (the pair clears), and
/// against the classification's refusals all read as R-reach.
#[test]
fn a_graze_is_refused_by_name() {
    let g = [0.25, -0.25, 0.25];
    let trough = net(&|i, j| g[i] - 0.25 * f64::from(u8::try_from(j).unwrap()));
    let s = read(&level(0.0), &trough);
    assert!(
        matches!(s, Section::Tangent(read) if read == geom_brep::BoundaryRead::Crossing.erased()),
        "the graze is a tangency: {s:?}"
    );
}

/// **A wall within the band of the plane everywhere is refused, named.**
/// A biquadratic planar wall tilted so that its every point lies within
/// a tenth of the zero band of the plane `z = 0`: the hull decides it on
/// the plane, a coincidence, and the guard refuses it as a tangency,
/// named by the value. Red against the hull's coincidence dropped (the sweep reads the
/// wall loop-free and the pair clears).
#[test]
fn a_wall_within_the_band_everywhere_is_refused_named() {
    let t = 0.1 * band().zero();
    let tilted = net(&|i, _| t * (f64::from(u8::try_from(i).unwrap()) - 1.0));
    let s = read(&level(0.0), &tilted);
    assert!(
        matches!(s, Section::Tangent(read) if read == SectionCertRead::PairCoincident.erased()),
        "the wall on the plane: {s:?}"
    );
}

/// **The hull is the first door, read with no march door.** A plane
/// clear of the dome's net (its middle control point stands at `z = ½`)
/// is apart (W0) before any reading, with or
/// without a lane: the pair's classification decides it at every scalar.
/// With no march door a plane that cuts the dome is R-lane: the scalar
/// does not march. Red against the hull read only behind the lane.
#[test]
fn the_hull_is_the_first_door_and_no_lane_has_no_arm() {
    let unlaned = |f: &Surface<f64>| {
        classify(
            f,
            &dome(),
            &geom_brep::Reach::Ball(geom_brep::ExtentBall::fixture(p(0.0, 0.0, 0.0), 1.0)),
            None,
            None,
            band(),
        )
    };
    for (what, apart) in [
        ("through the lane", read(&level(0.6), &dome())),
        ("with no lane", unlaned(&level(0.6))),
    ] {
        assert!(
            matches!(&apart, Section::Components { parts, .. } if parts.is_empty()),
            "{what}: {apart:?}"
        );
    }
    let unread = unlaned(&level(-0.1));
    assert!(matches!(unread, Section::NoLane("f64")), "{unread:?}");
}

/// **A plane stored far off is read at its pivot and charged the
/// shift.** The dome cut by a tilted plane through `(½, ½, −0.1)`, its
/// origin stored some 36 km off along it: the foot the reading moves the
/// origin to is found in `f64`, `9·10⁻¹³` m off the stored plane. The
/// witness stands within its pad of the stored plane's section, so at
/// least within it of the stored plane. Red at ε 1e-9 against the shift
/// left uncharged (the reading's band unpadded and the bracket reading
/// the foot's plane: the witness `1.6·10⁻¹²` off, its pad `1.1·10⁻¹²`).
#[test]
fn a_plane_stored_far_off_is_charged_its_pivots_shift() {
    let (through, normal) = (p(0.5, 0.5, -0.1), v(2.0, 3.0, 9.0));
    let stored = plane(p(30_000.5, -19_999.5, -0.1), normal);
    let c = lone(&read(&stored, &dome()));
    let w = c.witness.expect("a loop carries a witness");
    let off = ((w - through).dot(normal) / normal.norm()).abs();
    assert!(
        off <= c.pad,
        "the witness stands {off:e} off the stored plane, past its pad {:e}",
        c.pad
    );
}

/// A dome of revolution about `z`, its apex `(0, 0, 0)` the collapsed
/// side `v = 0` of its chart, its `u` row the rational circle (closed),
/// its rim `v = 1` the circle of radius 1 at `z = −½`.
pub(super) fn revolved_dome() -> Surface<f64> {
    let ku = KnotVector::clamped(
        vec![
            0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
        ],
        2,
    )
    .unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let s = std::f64::consts::FRAC_1_SQRT_2;
    let ring = [
        (1.0, 0.0, 1.0),
        (1.0, 1.0, s),
        (0.0, 1.0, 1.0),
        (-1.0, 1.0, s),
        (-1.0, 0.0, 1.0),
        (-1.0, -1.0, s),
        (0.0, -1.0, 1.0),
        (1.0, -1.0, s),
        (1.0, 0.0, 1.0),
    ];
    let profile = [(0.0, 0.0), (0.5, 0.0), (1.0, -0.5)];
    let mut control = Vec::new();
    let mut weights = Vec::new();
    for &(x, y, w) in &ring {
        for &(r, z) in &profile {
            control.push(p(r * x, r * y, z));
            weights.push(w);
        }
    }
    Surface::Nurbs(std::sync::Arc::new(
        geom::NurbsSurface::new(ku, kv, control, weights).unwrap(),
    ))
}

/// **A collapsed side bounds no face.** On the revolved dome the apex
/// side `v = 0` is a point, so a face may hold it with no edge there;
/// the rim `v = 1` is a curve in an open channel and bounds; the `u`
/// sides are the seam of a closed channel and do not. Red against the
/// collapse unread (the apex read as bounding).
#[test]
fn a_collapsed_side_bounds_no_face() {
    use geom_brep::{ChartAxis, ChartEnd, ChartSide};
    let side = |fixed, end| ChartSide { fixed, end };
    let dome = revolved_dome();
    for (s, want) in [
        (side(ChartAxis::V, ChartEnd::Low), false),
        (side(ChartAxis::V, ChartEnd::High), true),
        (side(ChartAxis::U, ChartEnd::Low), false),
        (side(ChartAxis::U, ChartEnd::High), false),
    ] {
        assert_eq!(
            crate::pcurves::chart_side_bounds(&dome, s, band()),
            want,
            "{s}"
        );
    }
}

/// **A loop through a pole is not cleared by reaching it.** A plane
/// through the revolved dome's apex, tilted 0.3 rad, meets it in a
/// closed curve of diameter `2·tan 0.3` through the apex, inside a face
/// the rim alone bounds; the apex is the chart's collapsed side `v = 0`,
/// with no edge on it, so W1′'s premise fails there. Through the apex
/// and a few tenths of a band either side, the classification refuses the
/// pose, naming the pole side, before the boundary pass or the sweep: the
/// pole is on the plane, which cuts the wall along no whole line of its
/// chart from there. Red
/// against the door dropped (the pass refuses the pole as a graze
/// instead); `a_collapsed_side_bounds_no_face` is the row that reds
/// without the guard's own condition.
#[test]
fn a_loop_through_a_pole_is_not_cleared_by_reaching_it() {
    let a = 0.3_f64;
    for d in [0.0, 0.3 * band().zero(), -0.3 * band().zero()] {
        let tilted = plane(p(0.0, 0.0, -d), v(a.sin(), 0.0, a.cos()));
        let door = geom_brep::pair_section(
            &tilted,
            &revolved_dome(),
            None,
            Some(geom_brep::SsiLane::marched()),
            band(),
        );
        assert!(
            matches!(&door, Err(geom_brep::SectionError::Unaccounted { cause })
                if cause.contains("collapses to a point")),
            "d {d:e}: the door refuses the pole: {door:?}"
        );
        let s = read(&tilted, &revolved_dome());
        let verdict = certify_section_pair(&s, false, band(), |_| Sheet::Not, at(None, None));
        assert!(
            !matches!(&verdict, Ok(c) if c.iter().any(|c| matches!(c, Cleared::Reaches(_)))),
            "d {d:e}: the loop through the apex is cleared by reaching a side: {s:?} {verdict:?}"
        );
    }
}

/// **A section through a pole is refused by name where the Boolean reads it.**
/// A plane through the dome's axis meets it in two whole lines of its chart
/// from the apex, which the section value lists and a split reads. Red against
/// `clear_of_poles` handing the section on, which this certificate then clears.
#[test]
fn a_section_through_a_pole_is_refused_by_name() {
    let (sin, cos) = 0.5_f64.sin_cos();
    let axial = plane(p(0.0, 0.0, 0.0), v(-sin, cos, 0.0));
    let dome = revolved_dome();
    let lane = Some(geom_brep::SsiLane::marched());
    let read_as = geom_brep::pair_section(&axial, &dome, None, lane, band());
    let Ok(geom_brep::SectionRead::Built(section)) = read_as else {
        panic!("the value lists the lines: {read_as:?}")
    };
    assert!(section.through_a_pole());
    let refused = super::super::section_table::clear_of_poles(section);
    assert!(
        matches!(&refused, Err(geom_brep::SectionError::Unaccounted { cause })
            if cause.contains("only a split reads the section from there yet")),
        "{refused:?}"
    );
    let s = read(&axial, &dome);
    let verdict = certify_section_pair(&s, false, band(), |_| Sheet::Not, at(None, None));
    assert!(verdict.is_err(), "{s:?} {verdict:?}");
}

/// The flat unit square in `z = 0`, a biquadratic.
fn square() -> Surface<f64> {
    net(&|_, _| 0.0)
}

/// **A sphere cutting a spline wall in one open branch is cleared.** The
/// sphere about `(½, −0.3, 0)` of radius `0.5` cuts the unit square in an
/// arc leaving and re-entering its `y = 0` side: the classification
/// (`spline_implicit`, the curved partner's hull, pass and sweep) reads
/// it loop-free, one component reaching the wall's chart boundary, which
/// clears by W1′. Red against the curved spline pairs routed to the
/// intractable arm, as before the arm classified them.
#[test]
fn a_sphere_cutting_a_spline_wall_in_one_open_branch_is_cleared() {
    let s = read(
        &Surface::Sphere {
            frame: geom::Frame::new(p(0.5, -0.3, 0.0), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
            radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
        },
        &square(),
    );
    assert_eq!(lone(&s).reaches, Some(Side::G), "{s:?}");
    assert_eq!(
        certify_section_pair(&s, false, band(), |_| Sheet::Not, at(IN, IN)),
        Ok(vec![Cleared::Reaches(Side::G)])
    );
}

/// **A cylinder cutting a spline wall in one open branch is cleared**,
/// the wall asked first: the vertical cylinder about `(½, −0.1)` of
/// radius `0.3` cuts the unit square's `y = 0` side twice. Red against
/// the curved spline pairs routed to the intractable arm.
#[test]
fn a_cylinder_cutting_a_spline_wall_in_one_open_branch_is_cleared() {
    let s = read(
        &square(),
        &Surface::Cylinder {
            frame: geom::Frame::new(p(0.5, -0.1, 0.0), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
            radius: geom::Radius::fixture(0.3, geom_core::Tol::witness()),
        },
    );
    assert_eq!(lone(&s).reaches, Some(Side::F), "{s:?}");
    assert_eq!(
        certify_section_pair(&s, false, band(), |_| Sheet::Not, at(IN, IN)),
        Ok(vec![Cleared::Reaches(Side::F)])
    );
}

/// **A spline wall touching a sphere at one point is read as a touch.**
/// The unit sphere standing on the dome's top: the classification decides
/// the top a touch (a critical point of the composite, its Hessian
/// definite, its value decided zero), and the guard reads the section as
/// that touch, at the top, named by its decision, which its touch arm
/// clears where the point lies outside either face. Red against the
/// decided touch read as the general rung's (intractable).
#[test]
fn a_spline_wall_touching_a_sphere_is_read_as_a_touch() {
    let s = read(
        &dome(),
        &Surface::Sphere {
            frame: geom::Frame::new(p(0.5, 0.5, 1.0), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        },
    );
    let Section::Touch(t) = &s else {
        panic!("a touch: {s:?}");
    };
    assert!(
        t.name == geom_brep::NurbsSectionRead::CriticalValue.erased()
            && (t.at - p(0.5, 0.5, 0.0)).norm() <= 1e-6,
        "the touch at the dome's top: {t:?}"
    );
}

/// **A spline node reads through its carried arcs.** The cross saddle
/// `z = 4(x − ½)(y − ½)` against `z = 0`: the value lists the node at the
/// centre and its four arcs, each carried on to the node (C5), so the
/// certificate reads the section through its components, the four arcs
/// one node-joined part reaching the wall's sides, rather than the
/// tangency the node was decided by. Red against a node read as R-tan
/// whose arcs are all carried (the certificate would refuse a section
/// the join builds).
#[test]
fn a_spline_node_reads_through_its_carried_arcs() {
    let a = [-0.5, 0.0, 0.5];
    let s = read(&level(0.0), &net(&|i, j| 4.0 * a[i] * a[j]));
    let Section::Components { parts, single } = &s else {
        panic!("read through its components: {s:?}");
    };
    assert!(
        *single && parts.len() == 1 && parts[0].reaches.is_some() && !parts[0].unbounded,
        "the four arcs one node-joined part reaching a side: {s:?}"
    );
}
