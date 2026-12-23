//! **The rests of a pair, and how far along each every point is within
//! the band of the other face** ([`crate::clearance::RestsOf`]), on the
//! neck prism ([`super::neck`]) in band and clear, and on the slotted
//! pyramid's walls, which share their apex alone. Compiled once per
//! scalar, under a module that names its `Scalar`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Bounds as _, Point3, Real as _, Tol, Vec3};

use super::{SCALAR, Scalar as T};
use crate::clearance::{
    AsksOf as _, Embedding, EngineRefusal, Read, RestLine, RestsOf as _, StrangerPart, Which,
    Within, head_level,
};
use crate::rest_rows::neck::{Built, PLACES, neck, neck_in};
use crate::{Body, EdgeKey, VertexKey};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// The edge between two vertices.
fn edge_between(body: &Body<T>, a: VertexKey, b: VertexKey) -> EdgeKey {
    body.edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let (s, t) = crate::query::edge_ends(body, e);
            (s, t) == (a, b) || (s, t) == (b, a)
        })
        .expect("an edge between the two")
}

/// A point of the body at `v`, at `f64`.
fn at(body: &Body<T>, v: VertexKey) -> Point3<f64> {
    use geom_core::spline::SpanLocate as _;
    let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    p.map(|x| {
        let (a, b) = x.structure_bracket().unwrap();
        geom::mid_param(a, b)
    })
}

/// The read of edge `e` among `reads`: its span and, per end, what was
/// reached.
fn read_of(reads: &[RestLine], e: EdgeKey) -> ((f64, f64), [Option<Within>; 2]) {
    reads
        .iter()
        .find(|r| r.edge == e)
        .map(|r| (r.span, r.heads))
        .unwrap_or_else(|| panic!("{e:?} is a rest: {reads:?}"))
}

/// **The neck's rests are the edges at its shared arc's ends, and each is
/// read within the band only beside the end it leaves from.** In band
/// and clear (the pinch is past where the edge first leaves, so it moves
/// nothing here):
/// - `X` against `Z`: its edges from `A` to `P` and from `B` to `C`, each
///   on what they share at its one end; `Z` against `X`: its walls'
///   vertical edges at `A` and `B`, each at its top.
/// - `X`'s edge from `A` leaves `Z` at a right angle, its distance to `Z`
///   the distance to `A`: it is read within the band from `A` out to the
///   band and no further, and stopped at the cutter's floor there.
///
/// - Its rest comes back within `d` of `Z` at `B`: in band it is read
///   in the band (the pinch, refused), and clear it is clear.
///
/// Red if a shared edge or an edge that meets nothing is read as a rest,
/// if an end is placed wrong, if the reading claims a point past the
/// head's level (soundness, to rounding), if it stops well short of it,
/// or if the pinch is not read in the band.
#[test]
fn the_necks_rests_are_read_within_the_band_only_beside_the_end_they_leave() {
    let k = band().escalate();
    let level = head_level(band());
    for (what, d) in [("in band", 0.5 * k), ("clear", 100.0 * k)] {
        let Built {
            body,
            faces,
            vertices: v,
        } = neck::<T>(d);
        let [x, z] = body
            .rests_of([faces["X"], faces["Z"]], band())
            .unwrap_or_else(|e| panic!("{what} at {SCALAR}: {e:?}"));
        let keys = |reads: &[RestLine]| {
            let mut k: Vec<EdgeKey> = reads.iter().map(|r| r.edge).collect();
            k.sort();
            k
        };
        let want = |pairs: [(&str, &str); 2]| {
            let mut k = pairs.map(|(a, b)| edge_between(&body, v[a], v[b])).to_vec();
            k.sort();
            k
        };
        assert_eq!(
            keys(&x),
            want([("At", "Pt"), ("Bt", "Ct")]),
            "{what}: X's rests"
        );
        assert_eq!(
            keys(&z),
            want([("At", "Ab"), ("Bt", "Bb")]),
            "{what}: Z's rests"
        );
        let e = edge_between(&body, v["At"], v["Pt"]);
        let (span, ends) = read_of(&x, e);
        let (from_a, from_p) = {
            let (s, _) = crate::query::edge_ends(&body, e);
            if s == v["At"] {
                (ends[0], ends[1])
            } else {
                (ends[1], ends[0])
            }
        };
        assert!(from_p.is_none(), "{what}: P is off what they share");
        let read = from_a.expect("read from A");
        assert!(
            read.stop.is_some(),
            "{what}: the edge is read past the band: {read:?}"
        );
        // The edge is a line of unit speed from either end.
        let start_is_a = crate::query::edge_ends(&body, e).0 == v["At"];
        let len = if start_is_a {
            read.reached - span.0
        } else {
            span.1 - read.reached
        };
        let (a, p) = (at(&body, v["At"]), at(&body, v["Pt"]));
        assert!(
            ((p - a).norm() - (span.1 - span.0)).abs() < 1e-9,
            "{what}: unit speed"
        );
        assert!(
            (0.9 * level..=level + ROUNDING).contains(&len),
            "{what} at {SCALAR}: a head {len:e} from A, the head's level {level:e}"
        );
        let rest = x.iter().find(|r| r.edge == e).and_then(|r| r.rest);
        assert!(
            match rest {
                Some(Read::InBand(gap)) => d < k && d <= gap.hi() && gap.lo() <= k,
                Some(Read::Clear) => d > k,
                _ => false,
            },
            "{what} at {SCALAR}: the rest of A's edge, back within {d:e} of Z at B: {rest:?}"
        );
    }
}

/// **What rounding may add to a distance the rows rebuild at `f64`**:
/// the head's level is a bound from above, so a head point past it by
/// more than this is a point the reading wrongly claimed.
const ROUNDING: f64 = 1e-14;

use crate::rest_rows::slotted_base as base;

/// **Walls that share their apex alone and part from it shallowly are
/// read within the band of each other out to where they part, from the
/// apex.** The slotted pyramid over half-widths `s` from `1e-3` to `1e-6`
/// (apex height 1): the wall over `y = −s` against the one over `y = s`.
/// Each of the first wall's edges at the apex is a rest, read from the
/// apex. Its distance to the other wall is at least its distance to that
/// wall's plane and at most its distance to the other wall's edge from
/// the apex to `(½, s)`, both linear from the apex, so the stretch
/// within the band ends between the two lengths at which they reach the
/// band. Red past the plane's length, to rounding (a point read within
/// the level that is not), or short of the edge's by more than a tenth (the reading
/// stops short of a stretch its boundary bounds). A half-width under a
/// thousand ε is skipped: under a coarse tolerance (the ε sweep's 1e-6)
/// the slot is a few ε wide and the pyramid is no body at all.
#[test]
fn walls_parting_shallowly_from_a_shared_apex_are_read_within_the_band_to_where_they_part() {
    let level = head_level(band());
    let widths = [1e-3, 1e-4, 1e-5, 1e-6];
    for s in widths.into_iter().filter(|&s| s >= 1e3 * tol().eps()) {
        let finished = crate::test_support_meeting::posed_pyramid_at::<T>(
            &base(s),
            [0.0, 0.0, 1.0],
            &crate::test_support_meeting::Pose::rest(),
            tol(),
        );
        let body: &Body<T> = &finished;
        let vertex = |p: [f64; 3]| {
            body.vertices()
                .map(|(v, _)| v)
                .find(|&v| (at(body, v) - Point3::new(p[0], p[1], p[2])).norm() < 1e-12)
                .unwrap()
        };
        let (apex, near_a, far_a, near_b, far_b) = (
            vertex([0.0, 0.0, 1.0]),
            vertex([0.5, -s, 0.0]),
            vertex([3.0, -s, 0.0]),
            vertex([0.5, s, 0.0]),
            vertex([3.0, s, 0.0]),
        );
        let wall = |n: VertexKey, f: VertexKey| {
            let of = |v| body.faces_of_vertex(v).unwrap();
            let (a, b, c) = (of(apex), of(n), of(f));
            *a.iter().find(|x| b.contains(x) && c.contains(x)).unwrap()
        };
        let [reads, _] = body
            .rests_of([wall(near_a, far_a), wall(near_b, far_b)], band())
            .unwrap_or_else(|e| panic!("s = {s} at {SCALAR}: {e:?}"));
        assert_eq!(
            reads.len(),
            2,
            "s = {s}: the first wall's two edges at the apex"
        );
        let (o, pb, fb) = (at(body, apex), at(body, near_b), at(body, far_b));
        let normal = (pb - o).cross(fb - o);
        let normal = normal * (1.0 / normal.norm());
        for r in &reads {
            let (e, span, ends) = (&r.edge, &r.span, &r.heads);
            let (start, end) = crate::query::edge_ends(body, *e);
            let (read, len) = match (start == apex, ends) {
                (true, [Some(r), None]) => (r, r.reached - span.0),
                (false, [None, Some(r)]) => (r, span.1 - r.reached),
                _ => panic!("s = {s}: {e:?} is read from the apex alone: {ends:?}"),
            };
            let far = at(body, if start == apex { end } else { start });
            let dir: Vec3<f64> = (far - o) * (1.0 / (far - o).norm());
            let plane = level / normal.dot(dir).abs();
            let along = pb - o;
            let along = along * (1.0 / along.norm());
            let to_edge = level / dir.cross(along).norm();
            assert!(
                read.stop.is_some(),
                "s = {s}: the edge leaves the band: {read:?}"
            );
            assert!(
                len <= plane + ROUNDING,
                "s = {s} at {SCALAR}: read within the band {len:e} from the apex, past {plane:e}"
            );
            assert!(
                len >= 0.9 * to_edge.min(plane),
                "s = {s} at {SCALAR}: read within the band {len:e}, short of {to_edge:e}"
            );
        }
    }
}

/// **Every rest of the slotted pyramid clears, at every slot width.** The
/// pyramid over half-widths `s` from `1e-3` to `1e-6`: each rest of each
/// pair that shares a vertex is read past the band of the other face. At
/// `s = 1e-6` four rests lie in the plane of the wall they are read
/// against and part from it only through its trim; their projection onto
/// that plane stands apart from its trim, so one placement clears them
/// (`part_distance::by_projection`). Red where a rest reads anything but
/// clear: undecided at its cuts where the projection is not read. A
/// half-width under a thousand ε is skipped (no body at the ε sweep's
/// 1e-6).
///
/// Every head stops at the cutter's floor, and the heads together make no
/// more than [`PYRAMID_CUTS`]. Red where the feet on a wall of a piece
/// nearly square to it are read as a line however loosely their chord is
/// known (`part_distance::plane_feet`): twelve heads at the apex then
/// spend their budgets, though every rest still clears.
///
/// At `Interval`, a half-width whose product with ε is under
/// [`PROJECTION_WIDTH_LIMIT`] stands down: there the projection onto the
/// slot's wall is as wide as the margin two rests beside the apex have
/// past the stop's error, and they read undecided at the cutter's floor
/// (the row `the-projection-onto-an-interval-plane-is-as-wide-as-its-…`
/// records the law).
#[test]
fn every_rest_of_the_slotted_pyramid_clears_at_every_slot_width() {
    let eps = tol().eps();
    let widths = [1e-3, 1e-4, 1e-5, 1e-6];
    for s in widths.into_iter().filter(|&s| s >= 1e3 * eps) {
        if SCALAR == "Interval" && s * eps < PROJECTION_WIDTH_LIMIT {
            test_utils::vacuity::stood_down(
                "the slotted pyramid's rests at Interval",
                &format!(
                    "s = {s:e} at eps = {eps:e}: s·eps under {PROJECTION_WIDTH_LIMIT:e}, where the \
                     projection onto the wall is as wide as two rests' margin"
                ),
            );
            continue;
        }
        let finished = crate::test_support_meeting::posed_pyramid_at::<T>(
            &base(s),
            [0.0, 0.0, 1.0],
            &crate::test_support_meeting::Pose::rest(),
            tol(),
        );
        let body: &Body<T> = &finished;
        let (lines, cuts) = crate::clearance::head_cuts_of(|| {
            crate::clearance::rest_census(body, band(), crate::clearance::STALL_CUTS)
        });
        assert!(
            !lines.is_empty(),
            "s = {s} at {SCALAR}: the pyramid has rests"
        );
        let not_clear: Vec<_> = lines
            .iter()
            .filter(|l| !matches!(l.rest, Some(crate::clearance::Read::Clear)))
            .collect();
        assert!(
            not_clear.is_empty(),
            "s = {s} at {SCALAR}: every rest clears: {not_clear:#?}"
        );
        let unfinished: Vec<_> = lines
            .iter()
            .flat_map(|l| l.heads.iter().flatten())
            .filter(|h| h.stop != Some(crate::clearance::RunStop::Floor))
            .collect();
        assert!(
            unfinished.is_empty(),
            "s = {s} at {SCALAR}: every head stops at the cutter's floor: {unfinished:?}"
        );
        assert!(
            cuts <= PYRAMID_CUTS,
            "s = {s} at {SCALAR}: the {} rests' heads made {cuts} cuts",
            lines.len()
        );
    }
}

/// **The cuts the slotted pyramid's 144 heads may make together**: they
/// make about 10,300 at ε `1e-9` and 11,400 at `1e-12`, some seventy
/// each, halving the piece at the leave to the floor. One head stopped on
/// its budget spends 4096 alone.
const PYRAMID_CUTS: u64 = 12_000;

/// **The least `s·ε` the slotted pyramid's rests are read at, at
/// `Interval`**: the slot wall's normal is about `2.6e-16 / s` wide, so
/// the projection's width goes as `1 / s` and the rests' margin past the
/// stop's error as `ε`. Two rests read undecided at `s·ε = 1e-16` and
/// every rest clears from `3e-16`, at ε from `3e-13` to `1e-9`; the
/// limit stands ten times over the first red.
const PROJECTION_WIDTH_LIMIT: f64 = 1e-15;

/// **The neck's pinch is read within the band at its rests, and the
/// clear neck's rests clear.** The neck prism with its top cap's edge
/// returning to within half a band of the wall ([`neck`]): the eight
/// rests that run along the pinch read inside the band, each with a
/// distance under the band, and the other forty clear; a hundred bands
/// clear, all forty-eight clear. Red where a placement is read on the
/// wrong side of a face (`by_placement`'s station: a rest past the pinch
/// clears).
#[test]
fn the_necks_pinch_is_read_within_the_band_and_the_clear_neck_clears() {
    let k = band().escalate();
    for (what, d, within) in [("pinch", 0.5 * k, 8), ("clear", 100.0 * k, 0)] {
        let lines =
            crate::clearance::rest_census(&neck::<T>(d).body, band(), crate::clearance::STALL_CUTS);
        assert_eq!(lines.len(), 48, "{what} at {SCALAR}: the neck's rests");
        let within_band = |l: &&RestLine| match l.rest {
            Some(crate::clearance::Read::InBand(d)) => Some(d.hi()),
            _ => None,
        };
        let inside: Vec<f64> = lines.iter().filter_map(|l| within_band(&l)).collect();
        let clear = lines
            .iter()
            .filter(|l| matches!(l.rest, Some(crate::clearance::Read::Clear)))
            .count();
        assert_eq!(
            (inside.len(), clear),
            (within, 48 - within),
            "{what} at {SCALAR}: {lines:#?}"
        );
        for hi in inside {
            assert!(
                hi < k,
                "{what} at {SCALAR}: a pinch rest {hi:e} under the band"
            );
        }
    }
}

/// **An edge that swings away and comes back into the band beside what
/// the faces share refuses its pair, naming the edge.** The neck prism in
/// five poses, `X` against `Z`: `X`'s edge from `A` to `P` leaves `Z` at
/// `A`, swings half a unit off it and comes back within `d` of it at `B`,
/// a vertex the two share, so no part off what they share reads it.
/// - Half a band: the asks refuse, naming that edge of `X` at `d`.
/// - A hundred bands: the asks clear, and the verdict door reads the pair
///   and the body embedded.
///
/// At `Interval` the rests stand down (`part_distance::RestAsk`): the
/// asks clear the pinch, which the pair's other readings do not see.
///
/// Red where the rests are not asked at `f64` or are asked at `Interval`,
/// or where the head is read as the rest (the clear neck refuses at `A`).
#[test]
fn an_edge_that_comes_back_into_the_band_refuses_its_pair_by_name() {
    let k = band().escalate();
    // Under 1e-9 the Newell plane of corners a hundred units out does not
    // close within the band, so no posed body is built there.
    let places = if tol().eps() < 1e-9 {
        &PLACES[..1]
    } else {
        &PLACES[..]
    };
    for &place in places {
        let what = place.name;
        let d = 0.5 * k;
        let pinched = neck_in::<T>(d, place);
        let pair = [pinched.faces["X"], pinched.faces["Z"]];
        let e = edge_between(
            &pinched.body,
            pinched.vertices["At"],
            pinched.vertices["Pt"],
        );
        let asked = pinched
            .body
            .asks_of(pair, band())
            .unwrap_or_else(|e| panic!("{what} at {SCALAR}: {e:?}"));
        if SCALAR == "Interval" {
            assert!(
                asked.is_none(),
                "{what} at {SCALAR}: no rest is asked: {asked:?}"
            );
        } else {
            let Some(EngineRefusal::Sliver { near: Some(n), .. }) = &asked else {
                panic!("{what} at {SCALAR}: the pinch refuses by name: {asked:?}");
            };
            assert_eq!(
                (n.of, n.stranger),
                (Which::First, StrangerPart::Edge(e)),
                "{what} at {SCALAR}"
            );
            // The rest's least distance is `d`; the reading stops at a
            // point it finds in the band.
            assert!(
                n.length.0 <= k && d - POSED_ROUNDING <= n.length.1,
                "{what} at {SCALAR}: found at {:?}, the pinch {d:e}",
                n.length
            );
        }
        let clear = neck_in::<T>(100.0 * k, place);
        let pair = [clear.faces["X"], clear.faces["Z"]];
        let asked = clear
            .body
            .asks_of(pair, band())
            .unwrap_or_else(|e| panic!("{what} at {SCALAR}: {e:?}"));
        assert!(asked.is_none(), "{what} at {SCALAR}, clear: {asked:?}");
        let geometric = crate::geometric(&clear.body, tol())
            .unwrap_or_else(|e| panic!("{what} at {SCALAR}, clear: tier 3 passes: {e:?}"));
        let budgets = crate::clearance::Budgets {
            max_cell_depth: crate::clearance::DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 1 << 16,
        };
        let all: Vec<_> = clear.body.faces().map(|(f, _)| f).collect();
        for (of, faces) in [("the pair", pair.to_vec()), ("the body", all)] {
            let verdict = crate::clearance::embedded(&geometric, faces, band(), budgets).verdict;
            assert!(
                matches!(verdict, Embedding::Embedded),
                "{what} at {SCALAR}, clear: {of}: {verdict:?}"
            );
        }
    }
}

/// What rounding may add to a distance at a body a hundred units out.
const POSED_ROUNDING: f64 = 1e-13;

/// **What each body's rests come to, and what they cost**
/// (measurement): every rest of every pair that shares an edge or a
/// vertex, on the cube, the slotted pyramid, the neck prism in band and
/// clear, and (at `f64`) the control tongue: the rests' readings by kind,
/// the heads' chords against the level, each head's stop, and the
/// seconds of the heads, of the rests and of the verdict door over the
/// body with its asks. Ignored: it asserts nothing; `rest_rows::oracle`
/// asserts what these read.
#[test]
#[ignore = "a measurement: prints each body's rests"]
fn what_the_rests_come_to() {
    let k = band().escalate();
    let pyramid = |s: f64| -> Body<T> {
        (*crate::test_support_meeting::posed_pyramid_at::<T>(
            &base(s),
            [0.0, 0.0, 1.0],
            &crate::test_support_meeting::Pose::rest(),
            tol(),
        ))
        .clone()
    };
    let mut cube = crate::test_support_fixtures::geometric_cube::<T>(tol()).body;
    crate::test_support_fixtures::describe_as_intersections(&mut cube, tol());
    for (name, body) in [
        ("cube", cube),
        ("pyramid s=1e-3", pyramid(1e-3)),
        ("pyramid s=1e-6", pyramid(1e-6)),
        ("neck 100 band", neck::<T>(100.0 * k).body),
        ("neck 0.5 band", neck::<T>(0.5 * k).body),
    ] {
        report(name, &body);
    }
    if SCALAR == "f64" {
        let t = crate::tongue_rows::at_f64::rows::the_tongue(
            5.0 * crate::tongue_rows::at_f64::rows::band(),
            1e-2,
            0.2,
            1.5,
        );
        report("control tongue", &t.body);
    }
}

/// One body's line of [`what_the_rests_come_to`].
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: a measurement that reads no
// bracket; the bound carries the body to the census and the verdict door, which read it
fn report<
    S: geom_core::Certifies
        + geom_core::CertifiedBounds
        + geom_brep::ScalarLanes
        + crate::props::AtRestPolicy,
>(
    name: &str,
    body: &Body<S>,
) {
    let level = head_level(band());
    let start = std::time::Instant::now();
    let (lines, head_cuts) = crate::clearance::head_cuts_of(|| {
        crate::clearance::rest_census(body, band(), crate::clearance::STALL_CUTS)
    });
    let census = start.elapsed().as_secs_f64();
    let door = crate::geometric(body, tol()).map(|g| {
        let all: Vec<_> = body.faces().map(|(k, _)| k).collect();
        let budgets = crate::clearance::Budgets {
            max_cell_depth: crate::clearance::DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 1 << 16,
        };
        let start = std::time::Instant::now();
        let tally = crate::clearance::ask_times::armed(|| {
            let _ = crate::clearance::embedded(&g, all, band(), budgets);
        });
        (
            start.elapsed().as_secs_f64(),
            tally.iter().map(|t| t.2).sum::<f64>(),
        )
    });
    let mut outcomes = std::collections::BTreeMap::<String, usize>::new();
    let mut stops = std::collections::BTreeMap::<String, usize>::new();
    let (mut lo, mut hi, mut heads, mut rests) = (f64::INFINITY, 0.0_f64, 0.0, 0.0);
    for l in &lines {
        let kind = match l.rest {
            None => "NoRest".to_owned(),
            Some(r) => format!("{r:?}").split('(').next().unwrap_or("").to_owned(),
        };
        *outcomes.entry(kind).or_default() += 1;
        for (end, h) in l.heads.iter().enumerate() {
            let Some(h) = h else { continue };
            *stops.entry(format!("{:?}", h.stop)).or_default() += 1;
            let from = if end == 0 { l.span.0 } else { l.span.1 };
            // from_f64: concrete — parameter places the reading reached, exact f64s
            let chord = (l.carrier.eval(geom_core::Interval::from_f64(from))
                - l.carrier.eval(geom_core::Interval::from_f64(h.reached)))
            .norm()
            .hi();
            (lo, hi) = (lo.min(chord / level), hi.max(chord / level));
        }
        heads += l.secs.0;
        rests += l.secs.1;
        if !matches!(l.rest, Some(Read::Clear)) || l.secs.1 > 0.1 {
            println!(
                "  {name} at {SCALAR}: {:?} {:?} heads {:?} {:?} rest {:?} secs {:?}",
                l.faces, l.edge, l.heads, l.split, l.rest, l.secs
            );
        }
    }
    println!(
        "REST {name} at {SCALAR}: {} rests {outcomes:?}; head stops {stops:?}; heads {lo:.4}..{hi:.4} \
         of the level; heads {heads:.3} s, {head_cuts} cuts, rests {rests:.3} s, census {census:.3} s; the door and its \
         asks {door:?} s",
        lines.len()
    );
}
