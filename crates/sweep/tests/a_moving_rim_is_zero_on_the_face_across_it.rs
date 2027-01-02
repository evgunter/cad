//! **A rim that moves with a box is read on the face across it by tier 3's
//! proof** (`topo::Tier3Facts::on_surface`): a crease's image on one face is
//! proved, as an identity, to lie on the other's surface, so the embedding
//! question does not measure it. Over a box a measured distance is as wide as
//! the rim's own place, and no smaller cell narrows it: every pair along the
//! rim splits to the pair budget, though each member certifies at its roots.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use geom_core::sym::{ParamSymbol, SymBudget, SymRules, with_session_rules};
use geom_core::{Decide, Interval, Point2, Point3, Real, RigidMotion, Sym, Tol, UnitVec3};
use sweep::Revolution;
use sweep::test_support::{finished, prism, prism_at, revolved_about_y_at};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, EmbeddingReport, embedded};
use topo::{AtRestPolicy, Body, Isometry};

type Boxed = Sym<Interval>;

fn tol() -> Tol {
    Tol::witness()
}

/// The round bodies: a rod, and three meridians turned about `y`, `y64ths` in
/// sixty-fourths of a metre. Their base stands at `s·w`, and the rod's top at
/// `0.9 + s·w`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Round {
    Rod,
    /// A disc, a cylinder and a sphere's zone cut off by a disc.
    Pot,
    /// A disc, a cylinder and a sphere's cap.
    Dome,
    /// A disc, a cone and a disc.
    Frustum,
}

fn round<T: Decide + AtRestPolicy>(kind: Round, move_by: T) -> Body<T> {
    let zero = T::zero();
    if kind == Round::Rod {
        let at = |x: f64| Point2::new(T::from_f64(x), zero);
        let height = T::from_f64(0.9) + move_by;
        return prism(
            vec![(at(-0.5), T::one()), (at(0.5), T::one())],
            height,
            tol(),
        );
    }
    let p = |x: f64, y: f64| Point2::new(x / 64.0, y / 64.0).map(T::from_f64);
    let base = |x: f64| Point2::new(T::from_f64(x / 64.0), move_by);
    let arc = |a, b, centre| profile::bulge_from_center(a, b, centre, profile::ArcSweep::Ccw);
    let mut meridian = vec![(base(0.0), zero), (base(4.0), zero)];
    match kind {
        Round::Rod => unreachable!("extruded above"),
        Round::Pot => meridian.extend([
            (p(4.0, 1.0), arc(p(4.0, 1.0), p(3.0, 8.0), p(0.0, 4.0))),
            (p(3.0, 8.0), zero),
            (p(0.0, 8.0), zero),
        ]),
        Round::Dome => meridian.extend([
            (p(4.0, 1.0), arc(p(4.0, 1.0), p(0.0, 3.0), p(0.0, -2.0))),
            (p(0.0, 3.0), zero),
        ]),
        Round::Frustum => meridian.extend([(p(2.0, 8.0), zero), (p(0.0, 8.0), zero)]),
    }
    revolved_about_y_at(meridian, Revolution::Full, tol())
}

/// `ask` at the symbolic scalar, handed a number uniform over ±`half`.
fn over<R>(half: f64, ask: impl FnOnce(Boxed) -> R) -> R {
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    let session = || {
        let name = ParamSymbol::new(test_utils::symbol_id("s"));
        ask(Sym::param_over(
            name,
            Interval::from_bounds(-half, half),
            -half,
            half,
        ))
    };
    with_session_rules(budget, SymRules::shipped(), session).0
}

/// The embedding question of the whole of `body`, in at most 200 pairs.
fn asked<T: Decide + geom_core::CertifiedBounds + topo::CertifiedPolicy>(
    body: &Body<T>,
) -> EmbeddingReport {
    let geometric = topo::geometric(body, tol()).expect("tier 3's local battery passes");
    let faces = body.faces().map(|(face, _)| face).collect();
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 200,
    };
    let band = geom_core::Band::linear(tol()).unwrap();
    embedded(&geometric, faces, band, budgets)
}

/// Asked of a rod before it is shelled: the shell's own gate has 65,536 pairs,
/// and where the rims are measured it takes gigabytes to spend them.
fn certifies_in_a_few_pairs<T: Decide + geom_core::CertifiedBounds + topo::CertifiedPolicy>(
    body: &Body<T>,
) {
    let told = asked(body);
    assert!(matches!(told.verdict, Embedding::Embedded), "{told:?}");
}

/// **Over a box a round body costs what its member costs**, to a few splits,
/// where the base moves by ±20 ε and by more. Red where the rim's distance is
/// measured: 200 pairs are spent on one rim, and 65,536 would be.
///
/// The frustum's slant keeps no proof, and is read by its distance: a member
/// is embedded, and over the box the pairs run out.
#[test]
fn a_round_body_over_a_box_costs_what_a_member_does() {
    let eps = tol().eps();
    for kind in [Round::Rod, Round::Pot, Round::Dome] {
        let member = asked(&round::<f64>(kind, 0.0));
        assert!(
            matches!(member.verdict, Embedding::Embedded),
            "{kind:?}: {member:?}"
        );
        let wide = if kind == Round::Rod { 1e4 } else { 30.0 };
        for half in [20.0 * eps, wide * eps] {
            let boxed = over(half, |s| asked(&round(kind, s)));
            assert!(
                matches!(boxed.verdict, Embedding::Embedded),
                "{kind:?} ±{half:e}: {boxed:?}"
            );
            assert!(
                boxed.receipt.splits <= member.receipt.splits + 4,
                "{kind:?} ±{half:e}: {:?} against {:?}",
                boxed.receipt,
                member.receipt
            );
        }
    }
    for half in [1e-10, 20.0 * eps, 30.0 * eps] {
        eprintln!(
            "ZZF {half:e} {:?}",
            over(half, |s| asked(&round(Round::Frustum, s)))
        );
    }
}

/// **A hole drilled along a block's own axis is read as a rod is, and one
/// whose drill a typed angle turned is not.** The drill stands along `z` and is
/// turned onto `y`, across the block's two sides, one of which moves. Turned an
/// exact quarter, its rims are proved on both. By the number `π/2`, whose cosine
/// is 6.1e-17, its axis stands off the sides' normal by as much: the rims are on
/// them only to a rounding, no identity says so, and the measured distance is as
/// wide as the box. Its member is embedded, and over the box the pairs run out
/// (`work/boxwidth/a-round-wall-turned-against-the-plane-it-meets-…`).
///
/// A rod turned whole by that number keeps its proof, as its end turned with it.
#[test]
fn a_hole_whose_drill_a_typed_angle_turned_keeps_no_proof() {
    fn quarter<T: Decide>(typed: bool) -> RigidMotion<T> {
        let x = UnitVec3::exact_x();
        if typed {
            RigidMotion::rotation(x, T::from_f64(-core::f64::consts::FRAC_PI_2)).unwrap()
        } else {
            RigidMotion::turned(Point3::origin(), x, geom_core::Turns::quarters(-1))
        }
    }
    fn drilled<T: Decide + geom_core::CertifiedBounds + topo::CertifiedPolicy>(
        typed: bool,
        move_by: T,
    ) -> Body<T> {
        let k = T::from_f64;
        let corner = |x: f64, y: T| (Point2::new(k(x), y), T::zero());
        let far = k(1.0) + move_by;
        let sides = vec![
            corner(-1.0, T::zero()),
            corner(1.0, T::zero()),
            corner(1.0, far),
            corner(-1.0, far),
        ];
        let block = prism_at(sides, k(-1.0), k(2.0), tol());
        let round = |x: f64| (Point2::new(k(x), T::zero()), T::one());
        let drill = prism_at(vec![round(-0.5), round(0.5)], k(-1.0), k(3.0), tol());
        let drill = topo::transform_rigid(&drill, &quarter(typed)).unwrap();
        let [block, drill] = [("the block", block), ("the drill", drill)]
            .map(|(what, body)| finished(what, body, tol()));
        let cut = topo::boolean::subtract(&block, &drill, tol()).expect("the drill cuts");
        topo::FinishedBody::into_body(cut.body().expect("a body").body.clone())
    }
    let proofs = |kept: Vec<BTreeSet<topo::EdgeKey>>| kept.iter().map(BTreeSet::len).sum::<usize>();
    for typed in [false, true] {
        let member = asked(&drilled::<f64>(typed, 0.0));
        assert!(matches!(member.verdict, Embedding::Embedded), "{member:?}");
        let (kept, boxed) = over(20.0 * tol().eps(), |s| {
            let body = drilled(typed, s);
            (proofs(fresh(&body)), asked(&body))
        });
        eprintln!("ZZD typed {typed}: kept {kept}, {boxed:?}");
        let (rod, whole) = over(20.0 * tol().eps(), |s| {
            let rod = topo::transform_rigid(&round(Round::Rod, s), &quarter(typed)).unwrap();
            (proofs(fresh(&rod)), asked(&rod))
        });
        assert_eq!(rod, 4, "turned whole");
        assert!(matches!(whole.verdict, Embedding::Embedded), "{whole:?}");
        if typed {
            assert_eq!(kept, 0);
            let spent = matches!(
                boxed.verdict,
                Embedding::Refused(topo::clearance::EngineRefusal::Budget { .. })
            );
            assert!(spent, "{boxed:?}");
        } else {
            assert_eq!(kept, 4);
            assert!(matches!(boxed.verdict, Embedding::Embedded), "{boxed:?}");
        }
    }
}

/// Each face's edges held on it by the proof, as `facts` keeps them: at no
/// distance. One that is held at a bound is another reading's.
fn held<T: geom_core::CertifiedEnclosure>(
    body: &Body<T>,
    facts: &topo::Tier3Facts<T>,
) -> Vec<BTreeSet<topo::EdgeKey>> {
    let faces = body.faces().map(|(face, _)| face);
    let proved = |f| {
        let held = facts.on_surface(f);
        held.filter(|(_, off)| T::held(off).metres() == 0.0)
            .map(|(e, _)| e)
            .collect()
    };
    faces.map(proved).collect()
}

fn fresh<T: Decide + geom_core::CertifiedBounds + topo::CertifiedPolicy>(
    body: &Body<T>,
) -> Vec<BTreeSet<topo::EdgeKey>> {
    let geometric = topo::geometric(body, tol()).expect("tier 3's local battery passes");
    held(body, geometric.facts())
}

/// **Only the symbolic scalar proves one, and it keeps the wall's side of
/// each rim alone**: a disc stores no image. At `f64` and `Interval` tier 3
/// keeps none, and the question's answers there rest on distances as before.
/// Asked at any scalar it leaves nothing on the record.
#[test]
fn a_rim_is_proved_at_the_symbolic_scalar_alone_and_off_the_record() {
    let none = |kept: Vec<BTreeSet<topo::EdgeKey>>| kept.iter().all(BTreeSet::is_empty);
    assert!(none(fresh(&round::<f64>(Round::Pot, 0.0))));
    assert!(none(fresh(&round::<Interval>(
        Round::Pot,
        Interval::zero()
    ))));

    let count = |kept: Vec<BTreeSet<topo::EdgeKey>>| kept.iter().map(BTreeSet::len).sum::<usize>();
    // The rod's four half rims, each on its disc.
    assert_eq!(over(1e-7, |s| count(fresh(&round(Round::Rod, s)))), 4);
    // The pot's two discs' rims, and both images of the rim between its walls.
    assert_eq!(over(1e-7, |s| count(fresh(&round(Round::Pot, s)))), 4);

    let record = |ask: &dyn Fn()| {
        let bracket = geom_core::k_stats::Bracket::open();
        ask();
        bracket.finish()
    };
    let point = record(&|| drop(fresh(&round::<f64>(Round::Pot, 0.0))));
    let boxed = record(&|| over(1e-9, |s| drop(fresh(&round(Round::Pot, s)))));
    let asked = |r: &geom_core::k_stats::Recorded| {
        let name = geom_brep::WithinBandRead::ImageOn.erased();
        r.verdicts.iter().any(|v| v.predicate == name)
            || r.escalations.iter().any(|e| e.predicate() == name)
    };
    assert!(!asked(&point) && !asked(&boxed));
}

/// **A proof goes with its body and with nothing else.** Slid, mirrored and
/// turned an exact quarter, a finished pot holds what tier 3 reads afresh on
/// the image. Turned by a typed angle, about a far axis, or by an angle that
/// is itself a box, it holds the source's still, and what is read afresh is
/// no more: the turned numbers are rounded. Gathered beside another it holds each arrival's own. Shelled, the
/// result holds what tier 3 reads afresh on it: its cavity's walls are other
/// surfaces, and their rims are asked anew.
#[test]
fn a_proof_is_carried_by_a_move_and_read_again_on_a_built_body() {
    over(1e-9, |s| {
        let pot = finished("the pot", round(Round::Pot, s), tol());
        let kept = held(&pot, pot.geometric().facts());
        assert!(kept.iter().any(|edges| !edges.is_empty()));
        assert_eq!(kept, fresh(&pot));

        let k = |x: f64| Boxed::from_f64(x);
        let slide = geom_core::Vec3::new(k(3.0), k(-0.5), k(0.25));
        let mirror =
            topo::Reflection::across_unit(Point3::new(k(5.0), k(0.0), k(0.0)), UnitVec3::exact_x());
        for (what, iso) in [
            (
                "slid",
                Isometry::Proper(RigidMotion::translation(slide).unwrap()),
            ),
            ("mirrored", Isometry::Improper(mirror)),
        ] {
            let moved = pot.moved_by(&iso, tol()).expect("the pot moves");
            let carried = held(&moved, moved.geometric().facts());
            assert_eq!(carried, kept, "{what}: the keys are the source's");
            assert_eq!(carried, fresh(&moved), "{what}");
        }
        let far = Point3::new(k(40.0), k(-7.0), k(3.0));
        let lean = UnitVec3::new(
            geom_core::Vec3::new(k(1.0), k(2.0), k(-0.5)),
            geom_core::test_support::StandIn::Reading,
            geom_core::Band::linear(tol()).unwrap(),
        )
        .expect("a direction");
        let by = |angle| RigidMotion::rotation_about_axis(far, lean, angle).unwrap();
        let quarter = geom_core::Turns::quarters(1);
        for (what, turn, exact) in [
            (
                "an exact quarter",
                RigidMotion::turned(far, UnitVec3::exact_x(), quarter),
                true,
            ),
            (
                "a typed quarter",
                by(k(core::f64::consts::FRAC_PI_2)),
                false,
            ),
            ("a typed angle", by(k(0.7)), false),
            ("an angle that is a box", by(k(0.7) + s), false),
        ] {
            let moved = pot.moved_by(&Isometry::Proper(turn), tol());
            let moved = moved.expect("the pot turns");
            let carried = held(&moved, moved.geometric().facts());
            assert_eq!(carried, kept, "{what}: the keys are the source's");
            let read = fresh(&moved);
            let no_more = read.iter().zip(&carried).all(|(a, b)| a.is_subset(b));
            assert!(no_more, "{what}: {read:?}");
            eprintln!(
                "ZZT {what} {}",
                read.iter().map(BTreeSet::len).sum::<usize>()
            );
            assert!(!exact || read == carried, "{what}: {read:?}");
        }

        let dome = finished("the dome", round(Round::Dome, s), tol());
        let far = Isometry::Proper(RigidMotion::translation(slide).unwrap());
        let dome = dome.moved_by(&far, tol()).expect("the dome moves");
        let mut join = topo::Assembled::<Boxed>::new();
        for piece in [&pot, &dome] {
            join.graft_finished(piece, None, tol()).expect("grafts");
        }
        let both = topo::finish_assembled(join, tol())
            .expect("the ⊔ finishes")
            .body;
        let carried = held(&both, both.geometric().facts());
        assert_eq!(carried, fresh(&both), "gathered");
        let own = |kept: &[BTreeSet<topo::EdgeKey>]| kept.iter().map(BTreeSet::len).sum::<usize>();
        assert_eq!(own(&carried), own(&kept) + own(&fresh(&dome)));

        certifies_in_a_few_pairs(&round(Round::Rod, s));
        let rod = finished("the rod", round(Round::Rod, s), tol());
        let shelled = topo::shell(&rod, k(0.05), tol(), geom_core::WorkAllowance::ONE)
            .expect("the rod shells");
        let result = &shelled.body;
        assert_eq!(
            held(result, result.geometric().facts()),
            fresh(result),
            "shelled"
        );
        assert_eq!(own(&fresh(result)), 8, "the outer rims and the cavity's");
    });
}

/// **A shell whose rims move leaves what each member leaves**: a rod whose
/// height is a box, shelled, against the rod shelled at three members. The
/// measured distance is open along every rim over the box, and the proof
/// answers there; neither is on the record, and nothing is left open.
#[test]
fn a_shelled_rods_record_over_a_box_is_each_members() {
    let half = 1e-7;
    let record = |ask: &dyn Fn()| {
        let bracket = geom_core::k_stats::Bracket::open();
        ask();
        bracket.finish()
    };
    fn shelled<T: Decide + geom_core::CertifiedBounds + topo::CertifiedPolicy>(move_by: T) {
        certifies_in_a_few_pairs(&round::<T>(Round::Rod, move_by));
        let rod = finished("the rod", round::<T>(Round::Rod, move_by), tol());
        topo::shell(
            &rod,
            T::from_f64(0.05),
            tol(),
            geom_core::WorkAllowance::ONE,
        )
        .expect("the rod shells");
    }
    let boxed = record(&|| over(half, shelled));
    assert!(boxed.escalations.is_empty(), "{:?}", boxed.escalations);
    for member in [-half, 0.0, half] {
        let at = record(&|| shelled::<f64>(member));
        assert_eq!(boxed.verdicts, at.verdicts, "at {member:e}");
    }
}

/// **A box holding a member whose faces do not cross at the rim, or whose
/// body meets itself, is never told embedded**:
///
/// - a dome whose cap is, at `s = 0`, the half of its sphere: there the cap
///   leaves the foot in its tangent plane, and the rim is no crease;
/// - a rod with a round void in it, whose end the rod's moving end passes
///   for some members. The two ends share no edge, so no proof speaks of them.
#[test]
fn a_box_that_holds_a_member_out_of_bounds_is_not_embedded() {
    let domed = |s: Boxed| -> Option<Embedding> {
        let k = |x: f64| Boxed::from_f64(x);
        let (foot, centre) = (
            Point2::new(k(0.5), k(0.25)),
            Point2::new(k(0.0), k(0.25) + s),
        );
        let radius = (k(0.25) + s * s).sqrt();
        let pole = Point2::new(k(0.0), centre.y + radius);
        let arc = profile::bulge_from_center(foot, pole, centre, profile::ArcSweep::Ccw);
        let base = |x: f64| (Point2::new(k(x), k(0.0)), k(0.0));
        let meridian = vec![base(0.0), base(0.5), (foot, arc), (pole, k(0.0))];
        let plane = profile::SketchPlane::xy();
        let drawn = profile::Profile::new(plane, vec![profile::test_support::bulge_loop(meridian)])
            .validate(tol())
            .ok()?;
        let axis = sweep::RevolveAxis {
            origin: base(0.0).0,
            dir: geom_core::Vec2::new(k(0.0), k(1.0)),
        };
        let dome = sweep::revolve(&drawn, axis, Revolution::Full, tol()).ok()?;
        let body = topo::LeafBody::into_body(dome.body);
        topo::geometric(&body, tol()).ok()?;
        Some(asked(&body).verdict)
    };
    let told = over(1e-3, domed);
    assert!(!matches!(told, Some(Embedding::Embedded)), "{told:?}");

    let hollow = |s: Boxed| {
        use topo::voids::{VoidContainment, VoidEvidence, insert_void};
        let mut rod = round(Round::Rod, s);
        let at = |x: f64| Point2::new(Boxed::from_f64(x), Boxed::zero());
        let round_void = vec![(at(-0.25), Boxed::one()), (at(0.25), Boxed::one())];
        let void = prism(round_void, Boxed::from_f64(0.45), tol());
        let up = geom_core::Vec3::new(Boxed::zero(), Boxed::zero(), Boxed::from_f64(0.4495));
        let up = RigidMotion::translation(up).unwrap();
        let void = topo::transform_rigid(&void, &up).unwrap();
        let (solid, _) = rod.solids().next().unwrap();
        let inside = VoidContainment::Carried {
            sign: geom_core::Sign::Positive,
        };
        let shells = void.shells().map(|(shell, _)| (shell, inside));
        let shells = shells.collect();
        insert_void(&mut rod, solid, void, &VoidEvidence { shells }).unwrap();
        topo::geometric(&rod, tol())
            .map(|_| asked(&rod).verdict)
            .ok()
    };
    // The rod's end stands at 0.9 + s, and the void's at 0.8995.
    let clear = over(1e-4, hollow);
    assert!(matches!(clear, Some(Embedding::Embedded)), "{clear:?}");
    let crossed = over(1e-3, hollow);
    assert!(!matches!(crossed, Some(Embedding::Embedded)), "{crossed:?}");
}
