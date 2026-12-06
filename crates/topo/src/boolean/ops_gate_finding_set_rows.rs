//! **The Boolean's gate answers the finish's finding set where
//! completion refuses** (`crate::finish::fed`): a body whose completion
//! refuses, fed to the gate, answers the same findings as `finish` on
//! that body, and never `Ok` — one body, one finding set at every door.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;

use crate::body::Body;
use crate::entity::HalfEdgeKey;

fn set(r: Vec<crate::ValidationError>) -> Vec<String> {
    let mut v: Vec<String> = r.iter().map(|e| format!("{e:?}")).collect();
    v.sort();
    v
}

/// Every half-edge with a stored joint element: its face's images
/// dropped and the element made stale, so completion walks the loop on
/// the kept element. Where completion refuses, the gate's answer and
/// the finish's are compared.
#[test]
fn r2_gate_answers_the_finish_set_where_completion_refuses() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let mut base: Body<f64> = crate::test_support_fixtures::seamless_drum(1.0, 2.0, tol);
    assert!(
        crate::finish::complete_in_place(&mut base, tol)
            .unwrap()
            .is_empty()
    );
    crate::finish(crate::Built::of(base.clone()), tol).expect("the drum finishes");
    let jointed: Vec<HalfEdgeKey> = base
        .half_edges
        .keys()
        .filter(|&he| base.joint(he).is_some())
        .collect();
    assert!(!jointed.is_empty(), "the drum stores a joint element");
    let mut exercised = 0;
    let mut report = Vec::new();
    for he in jointed {
        let face = base.face_of_half_edge(he).unwrap();
        for shift in [1i32, -1, 2] {
            let mut body = base.clone();
            for h in body.proven_face(face).half_edges() {
                body.detach_pcurve(h);
            }
            let el = body.joint(he).unwrap().deck();
            body.attach_joint(
                he,
                crate::joint::JointElement(crate::joint::Deck {
                    u: el.u + shift,
                    ..el
                }),
            );
            let mut probe = body.clone();
            let refused = crate::finish::complete_in_place(&mut probe, tol).unwrap();
            let finish = crate::finish(crate::Built::of(body.clone()), tol)
                .map(drop)
                .map_err(|e| e.as_slice().to_vec());
            let gate = super::gate(body.clone(), &super::Held::nothing(), band, tol);
            let gate = match gate {
                Ok(_) => Ok(()),
                Err(crate::boolean::BooleanError::ResultInvalid { findings }) => {
                    Err(findings.as_slice().to_vec())
                }
                Err(other) => panic!("{he:?} shift {shift}: the gate answered {other:?}"),
            };
            report.push(format!(
                "{he:?} shift {shift}: refused {} finish {:?} gate {:?}",
                refused.len(),
                finish.as_ref().map_err(|e| e.len()),
                gate.as_ref().map_err(|e| e.len())
            ));
            if refused.is_empty() {
                continue;
            }
            exercised += 1;
            let finish = finish.expect_err("completion refused, the finish refuses");
            let gate = gate.expect_err("completion refused, the gate refuses");
            assert_eq!(set(gate), set(finish), "{he:?} shift {shift}");
        }
    }
    println!("{}", report.join("\n"));
    assert!(
        exercised > 0,
        "no plant made completion refuse:\n{}",
        report.join("\n")
    );
}

/// **The gate's refused set holds what the body's records find.** As
/// the row above, the gate holding a record with no touch behind it
/// (the drum's two caps, a height apart): where completion refuses, the
/// gate answers the finish's set of the body WITH that record, the one
/// set at every door.
///
/// **It shows equality only.** On each of the three planted bodies
/// tier 3's own findings stop the gate before it reads a record, so
/// the set with the record held is the set without it (the count is
/// printed: 0 of 3 differ) and no record's finding is in either. The
/// row holds the two doors to one set; it would go red, where the
/// refused set is read with no record, only on a body whose completion
/// refuses and whose gate still reads its records, and no fixture here
/// is one.
#[test]
fn the_gates_refused_set_is_the_finishs_with_the_records_it_holds() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let mut base: Body<f64> = crate::test_support_fixtures::seamless_drum(1.0, 2.0, tol);
    assert!(
        crate::finish::complete_in_place(&mut base, tol)
            .unwrap()
            .is_empty()
    );
    let caps: Vec<crate::FaceKey> = base
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            base.face(f)
                .is_some_and(|face| matches!(face.surface(), Ok(crate::Surface::Plane { .. })))
        })
        .collect();
    let [bottom, top] = caps[..] else {
        panic!("the drum has two caps: {caps:?}");
    };
    let mut records = crate::ContactRecords::default();
    records.extend([crate::Cited::new(
        crate::Contact::new(
            &base,
            crate::boolean::Cell::Face(bottom),
            crate::boolean::Cell::Face(top),
        )
        .unwrap(),
        crate::Cites::decided(0),
    )]);
    let held = super::Held {
        contacts: Box::leak(Box::new(records.clone())),
        // The op returns the one row the record cites.
        rows: 1,
        records: [Box::leak(Box::default()), Box::leak(Box::default())],
    };
    let jointed: Vec<HalfEdgeKey> = base
        .half_edges
        .keys()
        .filter(|&he| base.joint(he).is_some())
        .collect();
    let mut exercised = 0;
    let mut on_the_record = 0;
    for he in jointed {
        let face = base.face_of_half_edge(he).unwrap();
        for shift in [1i32, -1, 2] {
            let mut body = base.clone();
            for h in body.proven_face(face).half_edges() {
                body.detach_pcurve(h);
            }
            let el = body.joint(he).unwrap().deck();
            body.attach_joint(
                he,
                crate::joint::JointElement(crate::joint::Deck {
                    u: el.u + shift,
                    ..el
                }),
            );
            let mut probe = body.clone();
            if crate::finish::complete_in_place(&mut probe, tol)
                .unwrap()
                .is_empty()
            {
                continue;
            }
            exercised += 1;
            let finish = |records: &crate::ContactRecords| {
                crate::finish(
                    crate::Built::of(body.clone()).recording(records.clone()),
                    tol,
                )
                .map(drop)
                .expect_err("completion refused, the finish refuses")
                .as_slice()
                .to_vec()
            };
            let with = set(finish(&records));
            let without = set(finish(&crate::ContactRecords::default()));
            let gate = match super::gate(body.clone(), &held, band, tol) {
                Err(crate::boolean::BooleanError::ResultInvalid { findings }) => {
                    set(findings.as_slice().to_vec())
                }
                other => panic!(
                    "{he:?} shift {shift}: the gate answered {:?}",
                    other.map(drop)
                ),
            };
            assert_eq!(gate, with, "{he:?} shift {shift}");
            if with != without {
                on_the_record += 1;
            }
        }
    }
    assert!(exercised > 0, "no plant made completion refuse");
    println!("{on_the_record} of {exercised} sets hold a finding of the record");
}

/// **A record citing a row the op does not return refuses at the
/// gate**: the drum's caps recorded touching, citing row 0, gated with
/// no row and then with the one it cites. Red where the gate finishes a
/// body whose record names nothing, or where the range check refuses a
/// record whose row is returned.
#[test]
fn a_record_citing_past_the_ops_rows_refuses_at_the_gate() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let body: Body<f64> = crate::test_support_fixtures::seamless_drum(1.0, 2.0, tol);
    let caps: Vec<crate::FaceKey> = body
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            body.face(f)
                .is_some_and(|face| matches!(face.surface(), Ok(crate::Surface::Plane { .. })))
        })
        .collect();
    let [bottom, top] = caps[..] else {
        panic!("the drum has two caps: {caps:?}");
    };
    let mut records = crate::ContactRecords::default();
    records.extend([crate::Cited::new(
        crate::Contact::new(
            &body,
            crate::boolean::Cell::Face(bottom),
            crate::boolean::Cell::Face(top),
        )
        .unwrap(),
        crate::Cites::decided(0),
    )]);
    let contacts: &'static crate::ContactRecords = Box::leak(Box::new(records));
    let held = |rows| super::Held {
        contacts,
        rows,
        records: [Box::leak(Box::default()), Box::leak(Box::default())],
    };
    assert!(
        matches!(
            super::gate(body.clone(), &held(0), band, tol),
            Err(crate::boolean::BooleanError::JoinDesync { .. })
        ),
        "a record citing row 0 of no rows refuses as the op's defect"
    );
    assert!(
        !matches!(
            super::gate(body, &held(1), band, tol),
            Err(crate::boolean::BooleanError::JoinDesync { .. })
        ),
        "the row it cites returned, the range check passes it"
    );
}
