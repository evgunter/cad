//! **A loft's seam struts join its sections' canonical vertices.**
//!
//! At `f64` the body's seam struts (`seam_edges[l][j][0]`, the strut at
//! CANONICAL vertex `j`) join exactly that vertex's two world points,
//! bit for bit: the caps are the walls' own sections, and a wiring that
//! rotated a loop's canonical start or reversed its traversal fails
//! here.
//!
//! The strut row's expectation is built through `Profile::validate` on
//! the section at its own placement. That IS the call `loft_geometry`
//! makes at the door, so the row is not independent of the decision
//! under test; what it still pins independently is which canonical
//! vertex each strut is wired to.
//!
//! At `Interval` the loft validates its sections and builds its walls
//! at the lane scalar, and the struts' ends hold the `f64` ones. A section whose `f64` validation
//! decides and whose `Interval` validation escalates refuses at the
//! profile door, since every decision is certified at the lane.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Real, Tol};
use profile::{Profile, ProfileLoop, SketchPlane, test_support::bulge_loop};
use sweep::{Section, loft_body};
use topo::{Body, EdgeKey};

/// A circle as a two-vertex bulge loop — an ARC-bearing section, so
/// the canonical form carries real decisions (segment classification,
/// traversal sense) and the lift has arc carriers
/// to rebuild.
fn circle(r: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(-r, 0.0), 1.0),
        (Point2::new(r, 0.0), 1.0),
    ])
}

fn cone_sections() -> (Vec<Section>, Vec<SketchPlane<f64>>) {
    (
        vec![vec![circle(1.0)], vec![circle(0.625)]],
        vec![
            SketchPlane::xy(),
            SketchPlane::xy_at(Point3::new(0.0, 0.0, 1.5)),
        ],
    )
}

type Bits = (u64, u64, u64);

/// The world points of one section's CANONICAL loop 0, in canonical
/// vertex order, taken straight from the profile door at `f64`.
fn canonical_world_points(section: &Section, place: &SketchPlane<f64>) -> Vec<Point3<f64>> {
    let validated = Profile::new(*place, section.clone())
        .validate(Tol::witness())
        .expect("the section validates at f64");
    validated.regions()[0]
        .outer()
        .vertices()
        .iter()
        .map(|v| place.to_world(*v))
        .collect()
}

/// Strut `j`'s expected endpoints, as an unordered pair of coordinate
/// bit triples: canonical vertex `j` on the bottom section and on the
/// top one.
fn expected_struts() -> Vec<[Bits; 2]> {
    let (sections, places) = cone_sections();
    let bottom = canonical_world_points(&sections[0], &places[0]);
    let top = canonical_world_points(&sections[1], &places[1]);
    assert_eq!(bottom.len(), top.len());
    bottom
        .iter()
        .zip(&top)
        .map(|(b, t)| {
            let mut pair = [bits(*b), bits(*t)];
            pair.sort_unstable();
            pair
        })
        .collect()
}

fn bits(p: Point3<f64>) -> Bits {
    (p.x.to_bits(), p.y.to_bits(), p.z.to_bits())
}

/// An edge's two endpoint positions: `he_plus`'s start and
/// `he_minus`'s, which are the edge's two ends.
fn edge_points<T: Real>(body: &Body<T>, e: EdgeKey) -> [Point3<T>; 2] {
    let ed = body.get_edge(e).unwrap();
    [ed.he_plus, ed.he_minus].map(|h| {
        let v = body.get_half_edge(h).unwrap().start;
        *body.get_point(body.get_vertex(v).unwrap().point).unwrap()
    })
}

#[test]
fn each_seam_strut_joins_its_canonical_vertexs_two_world_points() {
    let (sections, places) = cone_sections();
    let lofted = loft_body::<f64>(
        &sections,
        &places,
        &sweep::LoftMatch::InOrder,
        1,
        Tol::witness(),
    )
    .expect("the loft builds");
    let want = expected_struts();
    assert_eq!(lofted.seam_edges.len(), 1, "one loop");
    assert_eq!(lofted.seam_edges[0].len(), want.len(), "one strut a vertex");
    for (j, e) in lofted.seam_edges[0].iter().flatten().enumerate() {
        let mut got = edge_points(&lofted.body, e.own().unwrap().first()).map(bits);
        got.sort_unstable();
        assert_eq!(got, want[j], "strut {j}");
    }
}

/// The loft at `Interval`.
mod interval {
    use super::cone_sections;
    use geom_core::{Interval, Point2, Point3, Tol};
    use profile::{Profile, ProfileLoop, SketchPlane, test_support::bulge_loop};
    use sweep::{LoftError, Section, SkinError, loft_body};

    /// **The separating shape.** Two vertices at `(∓h, 0)`, both bulge
    /// `b` — a pair of arcs whose carrier is far longer than the chord, so
    /// `validate`'s segment-pair gates run on quantities of wildly
    /// different magnitude. Their shared-vertex contact margin is zero at
    /// `f64` and an ENCLOSURE straddling the band's zero threshold at
    /// `Interval`: the same numbers, decided by one arithmetic and refused
    /// by the other.
    fn wide_arc(h: f64, b: f64) -> ProfileLoop<f64> {
        bulge_loop(vec![(Point2::new(-h, 0.0), b), (Point2::new(h, 0.0), b)])
    }

    fn wide_arc_pair(h: f64, b: f64) -> (Vec<Section>, Vec<SketchPlane<f64>>) {
        (
            vec![vec![wide_arc(h, b)], vec![wide_arc(h * 0.625, b)]],
            vec![
                SketchPlane::xy(),
                SketchPlane::xy_at(Point3::new(0.0, 0.0, h * 0.3)),
            ],
        )
    }

    /// **`(h, b)` where `f64` decides and `Interval` escalates, found at
    /// the run's own ε.** The class is broad — it is every configuration
    /// whose exact-at-`f64` margin is narrower than its `Interval`
    /// enclosure — but WHICH `(h, b)` lands in it depends on ε, because
    /// the enclosure's width comes from the arithmetic's scale and the
    /// band's from the tolerance. A pinned pair would gate three different
    /// questions on the gate's three ε rows, so the ladder is searched
    /// instead, and a run where NOTHING separates fails loudly rather than
    /// passing vacuously (that would mean the behaviour this row exists
    /// for is unreachable at that ε, which is a finding, not a green),
    /// except at ε 1e-6 and 1e-9, where every separating rung found stands
    /// past the session box and the rows stand down
    /// (`test_utils::vacuity::stood_down`) without their subject.
    /// A separating rung: `(h, b)` and the sections and planes it lofts.
    type Separating = (f64, f64, Vec<Section>, Vec<SketchPlane<f64>>);

    fn separating_pair() -> Option<Separating> {
        let s = Tol::witness().eps() * 1e9;
        let mut tried = Vec::new();
        let mut past_box = Vec::new();
        let mut refused = Vec::new();
        for h in [0.5, 5.0, 50.0, 500.0, 5000.0] {
            for b in [1e2, 1e3, 1e4, 1e5, 1e6] {
                let (sections, places) = wide_arc_pair(h * s, b);
                if sections
                    .iter()
                    .zip(&places)
                    .all(|(sec, p)| separates(sec, p))
                {
                    match loft_body::<f64>(
                        &sections,
                        &places,
                        &sweep::LoftMatch::InOrder,
                        1,
                        Tol::witness(),
                    ) {
                        Ok(_) => return Some((h * s, b, sections, places)),
                        Err(e) if format!("{e:?}").contains("OutsideSessionBox") => {
                            past_box.push(format!("({h}*s, {b})"));
                        }
                        Err(e) => refused.push(format!("({h}*s, {b}): {e:?}")),
                    }
                }
                tried.push(format!("({h}*s, {b})"));
            }
        }
        // The class is reached only by a pair whose arcs' circles are far
        // past the 1 km session box at this ε: inside it the enclosure's
        // width, a few ulps of the box, is far below the band, so no
        // in-box pair separates the two arithmetics, and every one that
        // does is refused by the box (D4 ¶4). That stands the row down,
        // loudly, at ε = 1e-6 and 1e-9 only:
        // at the least ε an in-box pair separates, so a stand-down there is red,
        // as is a separating pair the loft refuses for any other reason.
        assert!(
            refused.is_empty(),
            "a separating pair the loft refuses other than by the session box: {}",
            refused.join("; ")
        );
        if !past_box.is_empty() {
            let eps = Tol::witness().eps();
            assert!(
                eps > test_utils::least_eps(),
                "at eps = {eps} an in-box pair separates, yet every separating pair met is past \
                 the session box: {}",
                past_box.join(", ")
            );
            test_utils::vacuity::stood_down(
                "wire loft's separating pair",
                &format!(
                    "at eps = {eps} the pairs that separate the two arithmetics, {}, are all past \
                     the session box",
                    past_box.join(", ")
                ),
            );
            return None;
        }
        panic!(
            "no (h, b) on the ladder both separates the two arithmetics and lofts at f64, \
             at eps = {}: tried {}",
            Tol::witness().eps(),
            tried.join(", ")
        )
    }

    /// Does this section decide at `f64` and escalate at `Interval`?
    fn separates(section: &Section, place: &SketchPlane<f64>) -> bool {
        let raw = Profile::new(*place, section.clone());
        if raw.validate(Tol::witness()).is_err() {
            return false;
        }
        interval_escalates(&raw)
    }

    fn interval_escalates(raw: &Profile<f64>) -> bool {
        matches!(
            Profile::new(
                sweep::test_support::lift_places::<Interval>(
                    &[raw.plane],
                    geom_core::Tol::witness()
                )[0],
                sweep::test_support::lift_sections::<Interval>(core::slice::from_ref(&raw.loops))
                    .remove(0),
            )
            .validate(Tol::witness()),
            Err(profile::ProfileError::Escalated { .. })
        )
    }

    /// The `f64` half of the separating fixture: it validates and it
    /// lofts. The `Interval` half — the one that moved — is in the
    /// interval module below.
    #[test]
    fn the_wide_arc_section_decides_and_lofts_at_f64() {
        let Some((h, b, sections, places)) = separating_pair() else {
            return;
        };
        loft_body::<f64>(
            &sections,
            &places,
            &sweep::LoftMatch::InOrder,
            1,
            Tol::witness(),
        )
        .unwrap_or_else(|e| panic!("(h = {h}, b = {b}) lofts at f64: {e:?}"));
    }

    /// **A section the lane cannot decide refuses at the profile
    /// door.** `separating_pair` selects a section the `f64` arithmetic
    /// decides and the `Interval` arithmetic escalates on. The loft at
    /// `Interval` certifies each section decision at the lane, so it
    /// meets that escalation and refuses the section's profile, typed.
    #[test]
    fn a_section_whose_interval_validation_escalates_refuses_at_the_profile_door() {
        let Some((h, b, sections, places)) = separating_pair() else {
            return;
        };
        let lofted = loft_body::<Interval>(
            &sweep::test_support::lift_sections::<Interval>(&sections),
            &sweep::test_support::lift_places::<Interval>(&places, geom_core::Tol::witness()),
            &sweep::LoftMatch::InOrder,
            1,
            Tol::witness(),
        );
        assert!(
            matches!(
                lofted,
                Err(LoftError::Skin(SkinError::Section {
                    source: sweep::ProfileRefusal::Invalid(_),
                    ..
                }))
            ),
            "(h = {h}, b = {b}) at Interval: the loft certifies the section's decisions at \
             the lane and refuses its profile: {:?}",
            lofted.map(|_| ())
        );
    }

    /// **The cone loft's struts at `Interval` join the vertices' `f64`
    /// points**: its sections are circles, whose arcs' weights are
    /// enclosures there, and each strut's two ends hold the two world
    /// points of its canonical vertex, and no more than rounding beside.
    #[test]
    fn the_cone_lofts_struts_at_interval_hold_the_f64_world_points() {
        use geom_core::test_support::RawEnds as _;
        let (sections, places) = cone_sections();
        let lofted = sweep::test_support::loft_body_construction::<Interval>(
            &sweep::test_support::lift_sections::<Interval>(&sections),
            &sweep::test_support::lift_places::<Interval>(&places, geom_core::Tol::witness()),
            &sweep::LoftMatch::InOrder,
            1,
            Tol::witness(),
        )
        .expect("the cone lofts at Interval");
        let world: Vec<Vec<Point3<f64>>> = (sections.iter().zip(&places))
            .map(|(s, p)| super::canonical_world_points(s, p))
            .collect();
        assert_eq!(
            lofted.seam_edges[0].len(),
            world[0].len(),
            "one strut a vertex"
        );
        let holds = |p: &Point3<Interval>, q: &Point3<f64>| {
            [(p.x, q.x), (p.y, q.y), (p.z, q.z)]
                .iter()
                .all(|(p, q)| p.lo() <= *q && *q <= p.hi() && p.hi() - p.lo() < 1e-13)
        };
        for (j, e) in lofted.seam_edges[0].iter().flatten().enumerate() {
            let [a, b] = super::edge_points(&lofted.body, e.own().unwrap().first());
            let (low, high) = (&world[0][j], &world[1][j]);
            assert!(
                (holds(&a, low) && holds(&b, high)) || (holds(&b, low) && holds(&a, high)),
                "strut {j} joins {a:?} and {b:?}, its vertex's points {low:?} and {high:?}"
            );
        }
    }
}
