//! Review probes (a gather's census runs again only when its records
//! differ), R1: `topo::record_at_rest` beside the loop it replaced, and
//! the statement its return makes, over random censuses.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use geom_core::Tol;
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};
use test_utils::fuzz::{Rng, pinned};
use topo::{
    Backing, Body, Cited, Cites, Contact, ContactRecords, EntityId, OwnRow, RecordedAtRest,
    SolidKey, ValidationError,
};

type Groups = BTreeMap<SolidKey, u32>;

/// The loop as it stood before the change (main at `961d47a6c`), and how
/// often it ran the census.
fn old_loop(
    body: &Body<f64>,
    contacts: &ContactRecords,
    census: &mut dyn FnMut(&ContactRecords) -> Vec<ValidationError>,
    group: &Groups,
) -> (RecordedAtRest, usize) {
    const RECORDING_PASSES: usize = 4;
    let groups = |x: SolidKey, y: SolidKey| {
        let (gx, gy) = (*group.get(&x)?, *group.get(&y)?);
        (gx != gy).then_some((gx.min(gy), gx.max(gy)))
    };
    let recordable = |finding: &ValidationError| {
        let row = topo::census_contact_row(finding)?;
        let [x, y] = row.cells;
        let pair = groups(
            topo::census_cell_solid(body, x)?,
            topo::census_cell_solid(body, y)?,
        )?;
        Some((pair, row, Contact::new(body, x, y).ok()?))
    };
    let cite = |contacts: &ContactRecords, minted: &[((u32, u32), OwnRow, Contact)]| {
        let mut records = contacts.clone();
        records.extend(
            minted
                .iter()
                .zip(0u32..)
                .map(|((_, _, c), k)| Cited::new(*c, Cites::decided(k))),
        );
        records
    };
    let mut runs = 0;
    let mut minted: Vec<((u32, u32), OwnRow, Contact)> = Vec::new();
    let mut overlapping: BTreeSet<(u32, u32)> = BTreeSet::new();
    let mut findings = Vec::new();
    let mut read = 0;
    for pass in 1..=RECORDING_PASSES {
        let records = cite(contacts, &minted);
        read = minted.len();
        findings = census(&records);
        runs += 1;
        let found = findings
            .iter()
            .filter_map(|f| topo::census_uncleared_solids(body, f))
            .filter_map(|(x, y)| groups(x, y))
            .filter(|pair| !overlapping.contains(pair))
            .collect::<Vec<_>>();
        let mut changed = !found.is_empty();
        overlapping.extend(found);
        let before = minted.len();
        minted.retain(|(pair, ..)| !overlapping.contains(pair));
        changed |= minted.len() != before;
        if pass < RECORDING_PASSES {
            let mut kept = Vec::new();
            for finding in findings {
                match recordable(&finding).filter(|(pair, ..)| !overlapping.contains(pair)) {
                    Some(touch) => {
                        minted.push(touch);
                        changed = true;
                    }
                    None => kept.push(finding),
                }
            }
            findings = kept;
        }
        if !changed {
            break;
        }
    }
    if minted.len() != read {
        findings = census(&cite(contacts, &minted));
        runs += 1;
    }
    let recorded = RecordedAtRest {
        records: cite(&ContactRecords::default(), &minted),
        rows: minted.into_iter().map(|(_, row, _)| row).collect(),
        findings,
    };
    (recorded, runs)
}

/// Four blocks, three groups and one solid in none, and the findings a
/// scripted census draws from.
struct Stage {
    body: Body<f64>,
    groups: Groups,
    /// The bare census's touches between two groups.
    touches: Vec<ValidationError>,
    /// The touches, a touch of the ungrouped solid, an overlap of every
    /// pair, and a finding that is neither.
    pool: Vec<ValidationError>,
}

fn stage() -> Stage {
    let block = |(x0, x1): (f64, f64), (y0, y1): (f64, f64), (z0, z1): (f64, f64)| {
        let profile = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
        common::prism_z::<f64>(&profile, z0, z1, Tol::witness()).body
    };
    // Each stands on the last, overhanging it, so a pair has several
    // touches of several kinds.
    let mut body = block((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
    for next in [
        block((0.5, 1.5), (0.25, 0.75), (1.0, 2.0)),
        block((0.0, 1.0), (0.0, 1.0), (2.0, 3.0)),
        block((0.5, 1.5), (0.25, 0.75), (3.0, 4.0)),
    ] {
        topo::graft_disjoint_all_keyed(&mut body, &next).unwrap();
    }
    let solids: Vec<SolidKey> = body.solids().map(|(s, _)| s).collect();
    let groups: Groups = solids[..3].iter().copied().zip(0..).collect();
    let bare = topo::validate_pseudomanifold(&body, &ContactRecords::default(), Tol::witness())
        .expect_err("the blocks touch");
    let grouped = |f: &ValidationError| {
        topo::census_contact_row(f).is_some_and(|row| {
            row.cells.iter().all(|&c| {
                topo::census_cell_solid(&body, c).is_some_and(|s| groups.contains_key(&s))
            })
        })
    };
    let (touches, ungrouped): (Vec<_>, Vec<_>) = bare
        .into_iter()
        .filter(|f| topo::census_contact_row(f).is_some())
        .partition(grouped);
    assert!(
        touches.len() >= 2 && !ungrouped.is_empty(),
        "the premise: touches of both sorts: {touches:?} {ungrouped:?}"
    );
    let mut pool = touches.clone();
    pool.push(ungrouped[0].clone());
    let witness = body.vertices().next().unwrap().0;
    for (i, &outer) in solids.iter().enumerate() {
        for &inner in &solids[i + 1..] {
            pool.push(ValidationError::InstanceInterference {
                outer,
                inner,
                witness,
            });
        }
    }
    for reason in [topo::Undecidable::ThinInBand, topo::Undecidable::MayOverlap] {
        pool.push(ValidationError::CensusUndecidable {
            a: EntityId::Solid(solids[0]),
            b: EntityId::Solid(solids[1]),
            what: "a probe",
            reason,
        });
    }
    Stage {
        body,
        groups,
        touches,
        pool,
    }
}

fn contact(body: &Body<f64>, touch: &ValidationError) -> Contact {
    let [x, y] = topo::census_contact_row(touch).unwrap().cells;
    Contact::new(body, x, y).unwrap()
}

/// Up to four of the pool, touches three times in four, repeats allowed.
fn draw(stage: &Stage, rng: &mut Rng) -> Vec<ValidationError> {
    (0..rng.below(5))
        .map(|_| {
            let from = if rng.below(4) < 3 {
                &stage.touches
            } else {
                &stage.pool
            };
            from[rng.below(from.len())].clone()
        })
        .collect()
}

/// Records a caller's arrivals carried, some of them touches the script
/// finds again.
fn carried(stage: &Stage, rng: &mut Rng) -> ContactRecords {
    (0..rng.below(3))
        .map(|_| {
            let touch = &stage.touches[rng.below(stage.touches.len())];
            let cites = Cites::one(Backing::Carried {
                input: u32::try_from(rng.below(2)).unwrap(),
                record: u32::try_from(rng.below(3)).unwrap(),
            });
            Cited::new(contact(&stage.body, touch), cites)
        })
        .collect()
}

/// The new loop over `census`, and every pass's records and findings.
#[allow(clippy::type_complexity)]
fn new_loop(
    stage: &Stage,
    contacts: &ContactRecords,
    census: &mut dyn FnMut(&ContactRecords) -> Vec<ValidationError>,
) -> (RecordedAtRest, Vec<(ContactRecords, Vec<ValidationError>)>) {
    let mut passes = Vec::new();
    let recorded = topo::record_at_rest(
        &stage.body,
        contacts,
        |records| {
            assert!(passes.len() < 64, "the loop does not end");
            let findings = census(records);
            passes.push((records.clone(), findings.clone()));
            findings
        },
        &|s| stage.groups.get(&s).copied(),
    );
    (recorded, passes)
}

/// What a return states: the last pass read exactly the caller's records
/// and those returned, and every finding of it is returned, so no touch
/// left the findings for a record no pass read.
fn assert_last_pass_is_returned(
    contacts: &ContactRecords,
    recorded: &RecordedAtRest,
    passes: &[(ContactRecords, Vec<ValidationError>)],
) {
    let (read, found) = passes.last().unwrap();
    let mut returned = contacts.clone();
    returned.extend(recorded.records.rows().iter().cloned());
    assert_eq!(*read, returned, "the last pass read the returned records");
    assert_eq!(*found, recorded.findings, "the last pass's findings stand");
    assert!(
        recorded.records.cites_past(recorded.rows.len()).is_none(),
        "every record cites a returned row"
    );
}

/// **The loop beside the one it replaced, over censuses that are a
/// function of their records.** Equal wherever the old loop did not reach
/// its read past the last pass, and where the two part the new loop read
/// on past that one: a pair found overlapping there had records to drop.
/// Never more passes than the old loop where the two agree.
#[test]
fn over_a_census_of_its_records_the_loop_answers_as_the_old_one() {
    let stage = stage();
    let mut rng = pinned("gather_reads_once_differential", 0x10096);
    let (mut fewer, mut fifth, mut parted) = (0, 0, 0);
    for _ in 0..60_000 {
        let seed = rng.next_u64();
        // How often a pass finds nothing, which is what lets a script settle.
        let quiet = rng.below(4);
        let contacts = carried(&stage, &mut rng);
        let mut census = |records: &ContactRecords| {
            let mut h = std::hash::DefaultHasher::new();
            format!("{records:?}").hash(&mut h);
            let mut rng = Rng::from_seed(h.finish() ^ seed);
            if rng.below(4) < quiet {
                Vec::new()
            } else {
                draw(&stage, &mut rng)
            }
        };
        let (old, runs) = old_loop(&stage.body, &contacts, &mut census, &stage.groups);
        let (new, passes) = new_loop(&stage, &contacts, &mut census);
        assert_last_pass_is_returned(&contacts, &new, &passes);
        fifth += usize::from(runs == 5);
        if old == new {
            assert!(passes.len() <= runs, "{} passes for {runs}", passes.len());
            fewer += usize::from(passes.len() < runs);
        } else {
            assert_eq!(runs, 5, "the old loop settled, on another answer");
            assert!(passes.len() > 5);
            assert!(new.rows.len() < old.rows.len(), "only by dropping records");
            parted += 1;
        }
    }
    println!("fewer passes {fewer}, a fifth read {fifth}, parted {parted}");
    assert!(
        fewer > 100 && fifth > 100 && parted > 10,
        "the premise: {fewer} {fifth} {parted}"
    );
}

/// **The loop ends, and what it returns its last pass read, over censuses
/// that are no function of anything**: three passes may mint, and each
/// after them that runs another found one more of the three pairs of
/// groups overlapping.
#[test]
fn over_any_census_the_loop_ends_on_the_records_its_last_pass_read() {
    let stage = stage();
    let mut rng = pinned("gather_reads_once_any_census", 0x10096);
    let mut most = 0;
    for _ in 0..20_000 {
        let contacts = carried(&stage, &mut rng);
        let mut script = Rng::from_seed(rng.next_u64());
        let (new, passes) = new_loop(&stage, &contacts, &mut |_| draw(&stage, &mut script));
        assert_last_pass_is_returned(&contacts, &new, &passes);
        most = most.max(passes.len());
    }
    println!("most passes {most}");
    assert!((6..=7).contains(&most), "{most}");
}

/// **A touch found again though its record was read is read again**: the
/// record gains a citation, so the pass after reads other records of the
/// same cells. Red where the records are compared by their cells or their
/// number, which would take the touch out of the findings and stop.
#[test]
fn a_touch_found_again_beside_its_record_is_never_dropped() {
    let stage = stage();
    let touch = &stage.touches[0];
    let held: ContactRecords = std::iter::once(Cited::new(
        contact(&stage.body, touch),
        Cites::one(Backing::Carried {
            input: 0,
            record: 0,
        }),
    ))
    .collect();
    for contacts in [ContactRecords::default(), held] {
        let (new, passes) = new_loop(&stage, &contacts, &mut |_| vec![touch.clone()]);
        assert_eq!(
            passes.len(),
            4,
            "three passes record it, the last reports it"
        );
        assert_eq!(new.findings, std::slice::from_ref(touch));
        assert_last_pass_is_returned(&contacts, &new, &passes);
    }
}

/// **A caller's record that cites a row of its own numbering**: the
/// minted citation is numbered from 0 too, so it can be one the record
/// already holds. No caller hands such a record today (a `⊔`'s are all
/// `Backing::Carried`). Red at `70c27e38b`, which stops after one pass with
/// the touch in no finding and unconfirmed, where the old loop reports it.
#[test]
fn a_touch_the_callers_decided_record_names_is_not_dropped() {
    let stage = stage();
    let touch = &stage.touches[0];
    let contacts: ContactRecords =
        std::iter::once(Cited::new(contact(&stage.body, touch), Cites::decided(0))).collect();
    let mut old_census = |_: &ContactRecords| vec![touch.clone()];
    let (old, _) = old_loop(&stage.body, &contacts, &mut old_census, &stage.groups);
    assert_eq!(
        old.findings,
        std::slice::from_ref(touch),
        "the old loop reports it"
    );
    let (new, passes) = new_loop(&stage, &contacts, &mut |_| vec![touch.clone()]);
    assert_eq!(
        new.findings,
        std::slice::from_ref(touch),
        "{} passes",
        passes.len()
    );
}
