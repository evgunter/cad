//! **A solid whose spline wall runs across its chart's seam, at rest**
//! (`topo::test_support::barrel_solid`). A rim across the seam is one edge
//! whose image runs past the knot domain: its row certifies against the wall
//! itself, a period back (C4), and is stored as the placed copy. The volume
//! lane reads the face on the wall's net repeated past the seam, so the body
//! measures what it does cut on its seam.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::NurbsSurface;
use geom_brep::{ChartAxis, Pcurve};
use geom_core::Tol;
use topo::construction::Construct;
use topo::test_support::{
    barrel, barrel_solid, barrel_solid_split_on_the_seam, barrel_solid_windowed, barrel_volume,
};
use topo::{Body, validate_geometric};

fn tol() -> Tol {
    Tol::witness()
}

/// The solid cut at `a` and `b`, on the wall of period 1 that closes.
fn tube(a: f64, b: f64) -> Body<f64> {
    barrel_solid(&barrel(1.0, 0.0), (a, b), tol())
}

/// Each stored `General` row's midpoint `u`.
fn stored_middles(body: &Body<f64>) -> Vec<f64> {
    body.half_edges()
        .filter_map(|(he, _)| body.pcurve(he))
        .filter_map(|row| match row.pcurve() {
            Pcurve::General(image) => {
                let (t0, t1) = row.params();
                Some(image.eval(0.5 * (t0 + t1)).x)
            }
            _ => None,
        })
        .collect()
}

/// **A face across the seam certifies its rows and has its volume.** The
/// rims over `[0.95, 1.3]` are stated a period above their placed copy, whose
/// middle is `0.125`; the solid finishes, and measures its closed form
/// wherever it is cut: across the seam, close beside it, with the seam deep
/// in one face, and with one cut on it.
///
/// *Breaks if* a row past the seam is read on the boundary cell's extension
/// (the mint refuses the rims), if it is stored as it was stated and not as
/// placed (check 8 refuses the copy, and the middles leave the domain), or if
/// the volume lane reads the net past its domain (`1e-2` off).
#[test]
fn a_face_across_its_walls_seam_has_its_volume() {
    let middles = stored_middles(&tube(0.3, 0.95));
    assert_eq!(middles.len(), 4, "a wall row for each rim: {middles:?}");
    assert!(
        middles.iter().all(|u| (0.0..=1.0).contains(u))
            && middles
                .iter()
                .filter(|u| (*u - 0.125).abs() < 1e-12)
                .count()
                == 2,
        "every row is the placed copy: {middles:?}"
    );
    for cuts in [(0.3, 0.95), (0.05, 0.6), (0.25, 0.5), (0.0, 0.5)] {
        measures(&barrel(1.0, 0.0), cuts, 1e-12);
    }
}

/// **The seam's gap and its knots' rounding are charged**: a wall whose rows
/// stand a quarter of ε apart at the seam, and one whose period is `1.1`, so
/// no knot moves a lap on exactly, measure within what each is off by.
///
/// *Breaks if* the seam's row holds one side's points and not both, or if a
/// knot's rounding is not charged to the trim.
#[test]
fn a_seam_with_a_gap_and_a_period_that_rounds_are_measured() {
    let eps = tol().eps();
    measures(&barrel(1.0, 0.25 * eps), (0.3, 0.95), 4.0 * eps);
    measures(&barrel(1.1, 0.0), (0.33, 1.045), 1e-12);
}

/// **A face across the seam bounded by iso lines alone has its volume**: no
/// image of it leaves the knot domain, and its loop, lifted to the cover,
/// does.
///
/// *Breaks if* the rectangle lane, in either channel the net may close in,
/// takes the lifted loop for a rectangle of the net and reads the boundary
/// cells' extension (up to `2.5e-2` off, with a half-width of `1e-14`).
#[test]
fn a_face_of_iso_rows_across_its_walls_seam_has_its_volume() {
    for cuts in [
        (0.3, 0.95),
        (0.05, 0.95),
        (0.2, 0.7),
        (0.0625, 0.875),
        (0.25, 0.5),
        (0.001, 0.4),
        (0.4, 0.999),
    ] {
        for axis in [ChartAxis::U, ChartAxis::V] {
            let body = barrel_solid_split_on_the_seam(&barrel(1.0, 0.0), axis, cuts, tol());
            body_measures(body, cuts, 1e-12, 1e-12);
        }
    }
}

/// **A face across the seam that holds a ring has its volume**, the ring
/// before the seam, past it or over it, the wall closed in either channel:
/// every loop is read on the one net, repeated past the seam. The window planted in the wall is a face of the
/// wall as well, so the solid's volume is the barrel's, and its area too.
///
/// *Breaks if* the outline is read on the repeated net and the ring on the
/// wall's own, or if the ring's rows are placed on another lap than its
/// outline's.
#[test]
fn a_face_across_its_walls_seam_with_a_ring_has_its_volume() {
    let wall = barrel(1.0, 0.0);
    let whole = topo::test_support::finished("the barrel", tube(0.3, 0.95), tol());
    let area = topo::test_support::pinned_volume("the barrel", &whole, tol()).surface_area;
    for (axis, window) in [
        (ChartAxis::U, (0.96, 0.985)),
        (ChartAxis::U, (0.98, 1.03)),
        (ChartAxis::U, (1.0, 1.05)),
        (ChartAxis::U, (0.96, 1.0)),
        (ChartAxis::U, (1.1, 1.2)),
        (ChartAxis::V, (0.98, 1.03)),
        (ChartAxis::V, (1.0, 1.05)),
        (ChartAxis::V, (1.1, 1.2)),
    ] {
        let body = barrel_solid_windowed(&wall, axis, (0.3, 0.95), (window, (0.3, 0.7)), tol());
        assert_eq!(body.faces().map(|(_, f)| f.rings.len()).sum::<usize>(), 1);
        // Raw door: the window's face and its host are on one spline wall, whose join tier 3 leaves undecided (JoinUndecidedAtRest).
        let read = topo::test_support::measure_unvalidated(
            &body,
            tol(),
            topo::test_support::pinned_resolution(tol()),
        )
        .unwrap_or_else(|e| panic!("closed in {axis:?}, window {window:?}: {e:?}"))
        .met()
        .unwrap();
        let off = (read.volume - barrel_volume()).abs();
        assert!(
            off <= read.volume_pad + 1e-12 && read.volume_pad < 1e-4,
            "closed in {axis:?}, window {window:?}: {off:e} off, half-width {:e}",
            read.volume_pad
        );
        let off = (read.surface_area - area).abs();
        assert!(
            off < 1e-3,
            "closed in {axis:?}, window {window:?}: the area is {off:e} off"
        );
    }
}

/// The solid in `wall` cut at `cuts` measures ([`body_measures`]), to four
/// digits at least: the resolution asked is finer.
fn measures(wall: &NurbsSurface<f64>, cuts: (f64, f64), within: f64) {
    body_measures(barrel_solid(wall, cuts, tol()), cuts, within, 1e-4);
}

/// `body`, the barrel cut at `cuts`, finishes, and its volume is the closed
/// form's to `within`, its enclosure holding it to that and no wider than
/// `most` a side.
fn body_measures(body: Body<f64>, cuts: (f64, f64), within: f64, most: f64) {
    let body = topo::test_support::finished("the barrel", body, tol());
    let read = topo::test_support::pinned_volume("the barrel", &body, tol());
    let off = (read.volume - barrel_volume()).abs();
    assert!(
        off <= read.volume_pad + within && off < within + 1e-9 && read.volume_pad < most,
        "cut at {cuts:?}: {off:e} off, half-width {:e}",
        read.volume_pad
    );
}

/// **Each rim of the solid cut across the seam reads a convex crease**, the
/// two whose images run past it as the two that do not.
///
/// *Breaks if* a rim's stations read the net's partials on the boundary
/// cell's extension, or its span's normal turn over cells the knot domain
/// ends before.
#[test]
fn a_rim_across_the_seam_reads_the_crease_it_makes() {
    let band = geom_core::Band::linear(tol()).unwrap();
    let body = tube(0.3, 0.95);
    let mut rims = 0;
    for (k, _) in body.edges() {
        let params = body.stored_curve(k).unwrap().params();
        // The generators' interval; no rim's.
        if params == (0.0, 1.0) {
            continue;
        }
        rims += 1;
        let verdict = topo::edge_wedge(&body, k, band).unwrap();
        assert!(
            matches!(
                verdict,
                geom_brep::WedgeVerdict::Crease {
                    convexity: geom_brep::Convexity::Convex,
                    ..
                }
            ),
            "over {params:?}: {verdict:?}"
        );
    }
    assert_eq!(rims, 4);
}

/// **A split places each child's row over its own span.** A rim over
/// `[0.95, 1.3]` cut at `0.98` leaves a piece whose middle, read on the
/// parent's placed copy, is `-0.035`; its row is the copy a period up, at
/// `0.965`, and every row still certifies at rest.
///
/// *Breaks if* a child keeps its parent's copy (check 8 refuses the short
/// one), or is placed without its joints decided again (tier 3 finds the
/// loop open).
#[test]
fn a_split_across_the_seam_places_each_childs_row() {
    let mut body = tube(0.3, 0.95);
    let rim = body
        .edges()
        .find(|(k, _)| {
            body.stored_curve(*k)
                .is_ok_and(|c| c.params() == (0.95, 1.3))
        })
        .map(|(k, _)| k)
        .unwrap();
    body.split_edge(rim, 0.98, tol()).unwrap();
    let mut middles = stored_middles(&body);
    middles.sort_by(f64::total_cmp);
    let near = |u: f64| middles.iter().filter(|m| (*m - u).abs() < 1e-9).count();
    assert_eq!(
        (near(0.125), near(0.14), near(0.625), near(0.965)),
        (1, 1, 2, 1),
        "{middles:?}"
    );
    // Check 11 does not read the vertex the cut made: a chart image between
    // two surfaces is no arm of the join
    // (`work/honejoin/a-chart-image-between-two-surfaces-is-never-joined.md`).
    assert_eq!(validate_geometric(&body, tol()), Ok(()));
}

/// **A plane across a wall closed on itself refuses the split by name**,
/// the seam on an edge or inside a face. The section is a loop about the
/// wall, listed as one curve whose two ends meet at the seam, and an arc is
/// paired inside one run of its parameter.
///
/// *Breaks if* a face's crossings are paired without asking that each arc
/// that leaves one ends at the next.
#[test]
fn a_plane_across_a_wall_closed_on_itself_refuses_the_split_by_name() {
    // Pinned red at every row since LOFTMATCH PR 12204 (two turns of a loft's
    // edge closer than a thousandth of it are found): the tube closed on itself at
    // 0 and 0.5 now splits, where it refused the section unpaired (`work/loftmatch/a-plane-across-a-tube-closed-on-itself-splits-where-it-refused-since-pr-12204.md`).
    test_utils::pinned_red::row(
        tol().eps(),
        &test_utils::pinned_red::every_row(),
        "a plane across a wall closed on itself refuses the split by name",
        &["cut at 0 and 0.5: None"],
        a_plane_across_a_wall_closed_on_itself_refuses_the_split_by_name_row,
    );
}

/// The row [`a_plane_across_a_wall_closed_on_itself_refuses_the_split_by_name`] runs, under its pin.
fn a_plane_across_a_wall_closed_on_itself_refuses_the_split_by_name_row() {
    use topo::splitting::{SplitError, SplitReduceError, WallSectionFault};
    let across = topo::test_support::split_plane(
        geom_core::Point3::new(0.0, 0.0, 0.3),
        geom_core::Vec3::unit_z(),
        tol(),
    );
    for (a, b) in [(0.0, 0.5), (0.4, 0.95)] {
        let body = topo::finish(topo::Built::of(tube(a, b)), tol()).unwrap();
        let got = topo::split(&body, &across, tol());
        assert!(
            matches!(
                got,
                Err(SplitError::Reduce(SplitReduceError::WallSection {
                    why: WallSectionFault::Unpaired,
                    ..
                }))
            ),
            "cut at {a} and {b}: {:?}",
            got.err()
        );
    }
}

/// **A ring on a closed curved wall is read against its outline**: a window
/// over the seam or with a side on it, inside the outline, leaves tier 3 nothing to say of the
/// face's region, and one across the outline's generator past the seam is
/// not shown apart from it, on a net that closes in `u` and on one that
/// closes in `v`.
///
/// *Breaks if* a closed chart is exempt from the region arm, or if a ring
/// past the seam is read on another lap than its outline.
#[test]
fn a_ring_on_a_closed_wall_is_shown_apart_or_refused() {
    let region = |axis, window| {
        let wall = barrel(1.0, 0.0);
        let body = barrel_solid_windowed(&wall, axis, (0.3, 0.95), (window, (0.3, 0.7)), tol());
        let (face, record) = body.faces().find(|(_, f)| f.rings.len() == 1).unwrap();
        let loops = [record.outer, record.rings[0]];
        let mut found = validate_geometric(&body, tol()).err().unwrap_or_default();
        // The window's own face is on its host's wall, which tier 3 leaves undecided.
        found.retain(|e| !matches!(e, topo::ValidationError::JoinUndecidedAtRest { .. }));
        (found, face, loops)
    };
    for axis in [ChartAxis::U, ChartAxis::V] {
        for window in [(0.98, 1.03), (1.0, 1.1), (0.96, 1.0)] {
            assert_eq!(region(axis, window).0, [], "{axis:?}, window {window:?}");
        }
        let (found, face, loops) = region(axis, (1.2, 1.4));
        assert!(
            found.contains(&topo::ValidationError::LoopsNotShownApart { face, loops }),
            "{axis:?}: {found:?}"
        );
    }
}
