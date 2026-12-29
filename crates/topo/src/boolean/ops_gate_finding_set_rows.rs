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
                // chart-branch: maker — a row that states a stale element, a period off, for
                // completion to keep and the gate to refuse with the finish's finding set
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
        joined: super::CameFrom::default(),
        contacts: Box::leak(Box::new(records.clone())),
        // The op returns the one row the record cites.
        rows: 1,
        records: [Box::leak(Box::default()), Box::leak(Box::default())],
        wall_cuts: super::WallCuts::Settled,
        operands: None,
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
                // chart-branch: maker — a row that states a stale element, a period off, for
                // completion to keep and the gate to refuse with the finish's finding set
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
/// gate**: a bolt on a plate, its seat recorded by the census (records
/// citing rows `0..n`), gated with one row fewer than its records cite,
/// then with every row they cite. Red where the gate finishes a body
/// whose record names nothing, refuses it for anything but the range,
/// or refuses the body whose rows are all returned.
#[test]
fn a_record_citing_past_the_ops_rows_refuses_at_the_gate() {
    use crate::test_support_meeting::{Pose, posed_boxes};
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let body = posed_boxes(
        "a bolt on a plate",
        &[
            [(-0.2, 0.2), (-0.2, 0.2), (0.2, 1.2)],
            [(-1.0, 1.0), (-1.0, 1.0), (0.0, 0.2)],
        ],
        &Pose::rest(),
        tol,
    );
    let groups: std::collections::BTreeMap<crate::SolidKey, u32> =
        body.solids().map(|(s, _)| s).zip(0..).collect();
    let recorded = crate::record_at_rest(
        &body,
        &crate::ContactRecords::default(),
        |records| {
            crate::validate_pseudomanifold(&body, records, tol)
                .err()
                .unwrap_or_default()
        },
        &|s| groups.get(&s).copied(),
        geom_core::Band::linear(geom_core::Tol::witness()).expect("the witness band"),
    );
    let rows = recorded.rows.len();
    assert!(
        recorded.findings.is_empty() && rows > 0,
        "the premise: the seat is recorded: {:?}",
        recorded.findings
    );
    let contacts: &'static crate::ContactRecords = Box::leak(Box::new(recorded.records));
    let held = |rows| super::Held {
        joined: super::CameFrom::default(),
        contacts,
        rows,
        records: [Box::leak(Box::default()), Box::leak(Box::default())],
        wall_cuts: super::WallCuts::Settled,
        operands: None,
    };
    let body = crate::AtRestBody::into_body(body);
    match super::gate(body.clone(), &held(rows - 1), band, tol) {
        Err(crate::boolean::BooleanError::JoinDesync { what }) => assert_eq!(
            what, "a contact record cites a row the op does not return",
            "the range refuses"
        ),
        other => panic!(
            "a record citing row {} of {} rows refuses: {:?}",
            rows - 1,
            rows - 1,
            other.map(drop)
        ),
    }
    if let Err(e) = super::gate(body, &held(rows), band, tol) {
        panic!("every row its records cite returned, the body finishes: {e:?}");
    }
}

/// **A pair of the result is parted at rest only where every two faces it
/// came from are**: each of its faces is merged from a face of either piece,
/// and the first two that they came from stand apart. Red where only one of
/// the two is asked, where an area found or left unread in the operand
/// clears it, or where one operand answers for the other.
#[test]
fn a_joined_pair_is_apart_only_where_every_two_faces_it_came_from_are() {
    use crate::boolean::Operand;
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let records: &'static crate::ContactRecords = Box::leak(Box::default());
    let square = |x: f64| [(x, 0.0), (x + 1.0, 0.0), (x + 1.0, 1.0), (x, 1.0)];
    // A plate with a brick at the plate's top, `x` along it, and the rows of
    // the two merged faces.
    let pieces = |x: f64| {
        let low = crate::test_support::prism_z::<f64>(&square(0.0), 0.0, 1.0, tol);
        let high = crate::test_support::prism_z::<f64>(&square(x), 1.0, 2.0, tol);
        let mut both = low.body.clone();
        let keys = crate::graft_disjoint_all_keyed(&mut both, &high.body).unwrap();
        let of = |f| (keys.face(f).unwrap(), 1);
        let low = [(low.bottom_face, 0), (low.top_face, 0)];
        (both, low, [of(high.top_face), of(high.bottom_face)])
    };
    let rows = |side, (both, low, high): &(Body<f64>, [(_, i32); 2], [(_, i32); 2])| {
        let row = |&(f, _): &(crate::FaceKey, i32)| (side, both.solid_of_face(f).unwrap(), f);
        // The plate's underside and the brick's; the brick's top and the
        // plate's.
        [
            vec![row(&low[0]), row(&high[1])],
            vec![row(&high[0]), row(&low[1])],
        ]
    };
    let sliver = 1.0 - 5.0 * band.zero();
    let apart = pieces(3.0);
    // Two faces of the result, which nothing here reads.
    let (x, y) = {
        let mut keys = apart.0.faces().map(|(f, _)| f);
        (keys.next().unwrap(), keys.next().unwrap())
    };
    for (what, a, b, want) in [
        ("both apart", &apart, None, true),
        ("the second rests", &pieces(0.5), None, false),
        ("the second is not read", &pieces(sliver), None, false),
        ("apart in either operand", &apart, Some(&apart), true),
        ("rests in the other", &apart, Some(&pieces(0.5)), false),
        ("unread in the other", &apart, Some(&pieces(sliver)), false),
    ] {
        let mut from = std::collections::BTreeMap::new();
        let [mut xs, mut ys] = rows(Operand::A, a);
        if let Some(b) = b {
            let [more_x, more_y] = rows(Operand::B, b);
            xs.extend(more_x);
            ys.extend(more_y);
        }
        from.insert(x, xs);
        from.insert(y, ys);
        let mut held = super::Held {
            joined: super::CameFrom { from },
            contacts: records,
            rows: 0,
            records: [Box::leak(Box::default()), Box::leak(Box::default())],
            operands: super::Pass::First.uncut([&a.0, &b.unwrap_or(a).0]),
            wall_cuts: super::WallCuts::Settled,
        };
        let shown = |held: &super::Held<'_, f64>| {
            let shown = held.apart_at_rest(core::iter::once([x, y]), band, tol);
            shown.contains(&[x, y])
        };
        assert_eq!(shown(&held), want, "{what}");
        let cuts = super::CutsPerOperand::default();
        held.operands = super::Pass::CutIn(&cuts).uncut([&a.0, &b.unwrap_or(a).0]);
        assert!(!shown(&held), "{what}: with the operands cut in");
    }
}
