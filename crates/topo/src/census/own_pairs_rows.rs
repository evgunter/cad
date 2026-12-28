//! **A part's own pairs are read once for all its copies**
//! ([`super::OwnPairs`]): how many are read does not grow with the
//! copies or with the census's passes, what they find is reported at
//! every copy, a contact between two copies is found as it was, and the
//! gate's log is one at every scalar, whichever copies it read.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::finish::Assembled;
use crate::props::AtRestPolicy;
use crate::test_support_fixtures::brick;
use geom_core::{Interval, RigidMotion, Sym, SymBudget, Tol};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// `copies` copies of one finished body, each a motion of `step` past
/// the one before it.
fn row_of<T: AtRestPolicy + Decide>(
    part: &T::Finished,
    copies: usize,
    step: [f64; 3],
) -> Assembled<T> {
    let mut graft = Assembled::<T>::new();
    for k in 0..copies {
        let by = step.map(|s| T::from_f64(s * f64::from(u32::try_from(k).unwrap())));
        let motion = RigidMotion::translation(Vec3::new(by[0], by[1], by[2])).unwrap();
        graft.graft_finished(part, Some(motion), tol()).unwrap();
    }
    graft
}

/// The unit brick, finished.
fn unit_brick<T: AtRestPolicy + Decide>() -> T::Finished {
    let body = brick::<T>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol());
    crate::finish(crate::Built::of(body), tol()).unwrap()
}

/// A part whose own boundary crosses itself, finished with the embedding
/// question left unasked, which refuses it: what the census says of such a
/// part must not rest on that question having been asked.
fn crossing_part() -> <f64 as AtRestPolicy>::Finished {
    let body = super::self_touch::crossing_tetrahedra(0.125);
    crate::validate::unasked::during(|| crate::finish(crate::Built::of(body), tol()))
        .expect("nothing but the question refuses it")
}

/// The gate's census over `graft`, `passes` times, as
/// [`record_at_rest`] repeats it: each pass's findings, and how many
/// pairs inside one arrival the pair sweeps examined in it.
fn passes(graft: &Assembled<f64>, passes: usize) -> Vec<(Vec<ValidationError>, usize)> {
    let body = graft.body();
    let arrivals = &graft.arrivals;
    let mut own = OwnPairs::new(&arrivals.by_solid, arrivals.parts.first_of_each());
    let arrival = |cell| graft.arrival_of(census_entity_solid(body, cell).unwrap());
    (0..passes)
        .map(|_| {
            let mut trace = CensusTrace::default();
            let found = census_with(
                body,
                &ContactRecords::default(),
                band(),
                tol(),
                f64::region_lane(),
                CensusStrategy::Realized,
                None,
                super::Asked::Arrivals(&mut own),
                Some(&mut trace),
            );
            let CensusTrace {
                vv,
                ve,
                vce,
                vf,
                ef,
                ee,
                cee,
                backstop: _,
                aligned: _,
            } = trace;
            let inside = [vv, ve, vce, vf, ef, ee, cee]
                .iter()
                .flat_map(|sweep| sweep.examined())
                .filter(|&&(a, b)| arrival(a) == arrival(b))
                .count();
            (found, inside)
        })
        .collect()
}

/// **The own pairs read are the part's, and not the copies'**, and a
/// second pass reads none. Red where two copies of one body are not
/// known for one part, where a clean part's pairs are not passed by, or
/// where each pass reads them again.
#[test]
fn own_pairs_read_do_not_grow_with_the_copies_or_the_passes() {
    let part = unit_brick::<f64>();
    let read = |copies| {
        let read = passes(&row_of::<f64>(&part, copies, [3.0, 0.0, 0.0]), 2);
        assert!(read.iter().all(|(found, _)| found.is_empty()), "{read:?}");
        [read[0].1, read[1].1]
    };
    let one = read(1);
    assert!(one[0] > 0, "the part's own pairs are searched");
    assert_eq!(one[1], 0, "a second pass reads them again");
    assert_eq!(read(2), one);
    assert_eq!(read(5), one);
}

/// **A part whose own boundary crosses itself is reported at every
/// copy**, each finding naming that copy's cells, as the census reports
/// it with every pair read in place. Red where a part is called clean
/// whatever its pairs found.
#[test]
fn a_part_that_crosses_itself_is_reported_at_every_copy() {
    let part = crossing_part();
    let graft = row_of::<f64>(&part, 3, [40.0, 0.0, 0.0]);
    let in_place = census_and_certify(
        graft.body(),
        &ContactRecords::default(),
        band(),
        tol(),
        f64::region_lane(),
    );
    assert_eq!(in_place.len(), 12, "four pierces a copy: {in_place:?}");
    assert_eq!(passes(&graft, 1)[0].0, in_place);
    let gate = crate::finish_assembled(graft, tol()).unwrap();
    assert_eq!(gate.findings, in_place, "the gate reports each");
}

/// **One part's answer is not another's**: a part that crosses itself,
/// arriving after a clean one, is reported at both its copies. Red where
/// every finished arrival is taken for one part.
#[test]
fn a_crossing_part_after_a_clean_one_is_reported() {
    let clean = unit_brick::<f64>();
    let bad = crossing_part();
    let mut graft = Assembled::<f64>::new();
    for (part, x) in [(&clean, 0.0), (&bad, 40.0), (&clean, 80.0), (&bad, 120.0)] {
        let by = RigidMotion::translation(Vec3::new(x, 0.0, 0.0)).unwrap();
        graft.graft_finished(part, Some(by), tol()).unwrap();
    }
    let found = passes(&graft, 1).remove(0).0;
    assert_eq!(found.len(), 8, "four pierces a bad copy: {found:?}");
}

/// **An edge crossing in a curved face keeps its arrival from being
/// clean**: a spike through a drum's wall, one solid. Red where the
/// curved-face sweep's findings are not noted.
#[test]
fn an_edge_crossing_in_a_curved_face_keeps_its_arrival_from_being_clean() {
    use crate::test_support_fixtures::{prism_z, seamless_drum};
    let mut body = seamless_drum::<f64>(1.0, 4.0, tol());
    let spike = [(0.0, 1.0), (0.3, 0.75), (0.45, 0.8)];
    let spike = prism_z::<f64>(&spike, 1.0, 3.0, tol()).body;
    crate::instance::graft_disjoint(&mut body, &spike).unwrap();
    body.merge_all_solids().unwrap();
    let found = passes(&Assembled::<f64>::of_solids(body), 1).remove(0).0;
    let crosses = |e: &ValidationError| matches!(e, ValidationError::FaceThroughEdgeWedge { .. });
    assert!(found.iter().any(crosses), "{found:?}");
}

/// **A part with an own pair that escalates and finds nothing is not
/// clean**: its pairs are read in place, so the escalation reaches the
/// gate's log at every copy, as with every pair read in place. The part
/// is two towers on one base, a slot of 15 ε between them, one side of it
/// leaning away by 5 ε over its length: whether the two sides are parallel is
/// in the band, and they are decided apart. Red where only what finds
/// something keeps a part from being clean.
#[test]
fn an_own_pair_that_escalates_and_finds_nothing_is_read_in_place() {
    let eps = tol().get().eps;
    let (slot, lean) = (15.0 * eps, 5.0 * eps);
    let towers = [
        (0.0, 0.0),
        (2.0 + slot, 0.0),
        (2.0 + slot, 1.0),
        (1.0 + slot + lean, 1.0),
        (1.0 + slot, 0.5),
        (1.0, 0.5),
        (1.0, 1.0),
        (0.0, 1.0),
    ];
    let body = crate::test_support_fixtures::prism_z::<f64>(&towers, 0.0, 1.0, tol()).body;
    let part = crate::finish(crate::Built::of(body), tol()).unwrap();
    let escalated = |copies| {
        let graft = row_of::<f64>(&part, copies, [4.0, 0.0, 0.0]);
        let scope = geom_core::k_stats::Bracket::open();
        let in_place = census_and_certify(
            graft.body(),
            &ContactRecords::default(),
            band(),
            tol(),
            f64::region_lane(),
        );
        let read = scope.finish().escalations;
        assert!(in_place.is_empty(), "the pair finds nothing: {in_place:?}");
        let scope = geom_core::k_stats::Bracket::open();
        let gate = crate::finish_assembled(graft, tol()).unwrap();
        let logged = scope.finish().escalations;
        assert!(gate.findings.is_empty(), "{:?}", gate.findings);
        assert_eq!(logged, read, "{copies} copies");
        logged.len()
    };
    let one = escalated(1);
    assert!(one > 0, "the premise: an own pair escalates");
    assert_eq!(escalated(3), 3 * one);
}

/// **A contact between two copies is found and recorded** as with every
/// pair read in place: three bricks stacked face on face, whose contact
/// the face-pair arm finds, and three meeting along an edge, whose
/// contact the pair sweeps alone find. Red where a copy's pairs with
/// another copy are passed by with its own.
#[test]
fn a_contact_between_two_copies_is_found_and_recorded() {
    let part = unit_brick::<f64>();
    for step in [[0.0, 0.0, 1.0], [1.0, 0.0, 1.0]] {
        let graft = row_of::<f64>(&part, 3, step);
        let of = graft.arrivals.by_solid.clone();
        let in_place = record_at_rest(
            graft.body(),
            &ContactRecords::default(),
            |records| census_and_certify(graft.body(), records, band(), tol(), f64::region_lane()),
            &|solid| of.get(&solid).copied(),
            geom_core::Band::linear(geom_core::Tol::witness()).expect("the witness band"),
        );
        assert!(
            !in_place.rows.is_empty() && in_place.findings.is_empty(),
            "{step:?}: {in_place:?}"
        );
        let gate = crate::finish_assembled(graft, tol()).unwrap();
        assert_eq!(gate.rows, in_place.rows, "{step:?}");
        assert_eq!(gate.findings, in_place.findings, "{step:?}");
        let held = crate::FinishedBody::records(&gate.body);
        assert_eq!(held, &in_place.records, "{step:?}");
    }
}

/// What the gate logs of `copies` stacked bricks at `T`: each decision's
/// predicate, sign and role, and each candidate handed on.
fn logged<T: AtRestPolicy + Decide>(copies: usize) -> String {
    let graft = row_of::<T>(&unit_brick::<T>(), copies, [0.0, 0.0, 1.0]);
    let scope = geom_core::k_stats::Bracket::open();
    let gate = crate::finish_assembled(graft, tol()).unwrap();
    let record = scope.finish();
    assert!(gate.findings.is_empty(), "{:?}", gate.findings);
    assert!(record.escalations.is_empty(), "{:?}", record.escalations);
    assert!(!record.verdicts.is_empty());
    format!("{:?} {:?}", record.verdicts, record.marks)
}

/// **The gate's log is one at every scalar**, though `f64` reads one
/// copy's own pairs and the box scalars every copy's
/// (`crate::finish::Parts::shared`): the drive compares a box leaf's log
/// with the `f64` witness's, and refuses the leaf where they part
/// (`editor_core`'s `resolve/vdiff.rs`). Red where the own pairs are
/// read on the log.
#[test]
fn the_gates_log_is_one_at_f64_and_interval() {
    assert_eq!(logged::<f64>(2), logged::<Interval>(2));
}

/// [`the_gates_log_is_one_at_f64_and_interval`], at the symbolic scalar.
#[test]
fn the_gates_log_is_one_at_f64_and_sym() {
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    let (sym, _) = geom_core::sym::with_session(budget, || logged::<Sym<Interval>>(2));
    assert_eq!(logged::<f64>(2), sym);
}

/// **A part with an own pair that stands is not clean, whatever the pair
/// finds**: its name is on the gate's log at every copy, where the
/// certificate reads it. The part is two bricks meeting along an edge, the
/// touch on its records, so every pair of it that stands is answered for and
/// finds nothing. Red where only a finding or an escalation keeps a part
/// from being clean: the touch of one run that another run decides apart
/// would then be on neither's log.
#[test]
fn an_own_pair_that_stands_and_finds_nothing_is_named_at_every_copy() {
    use geom_core::k_stats::{CandidateRead, MarkItem};
    let pair = row_of::<f64>(&unit_brick::<f64>(), 2, [1.0, 0.0, 1.0]);
    let pair = crate::finish_assembled(pair, tol()).unwrap();
    assert!(!pair.rows.is_empty() && pair.findings.is_empty());
    let part = pair.body;
    let named = |copies| {
        let graft = row_of::<f64>(&part, copies, [40.0, 0.0, 0.0]);
        let scope = geom_core::k_stats::Bracket::open();
        let gate = crate::finish_assembled(graft, tol()).unwrap();
        let marks = scope.finish().marks;
        assert!(gate.findings.is_empty(), "{:?}", gate.findings);
        // The pair sweeps' own searches: another pass's names are read in
        // place whatever this one calls clean.
        let sweeps = [
            "census_vertex_vertex",
            "census_vertex_edge",
            "census_edge_edge",
        ];
        let stands = |m: &&geom_core::k_stats::Mark| {
            matches!(m.item, MarkItem::Named(CandidateRead::Stands, _))
                && sweeps.contains(&m.site.name)
        };
        marks.iter().filter(stands).count()
    };
    let one = named(1);
    assert!(one > 0, "an own pair stands, and is named");
    assert_eq!(named(3), 3 * one);
}
