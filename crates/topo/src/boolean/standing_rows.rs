//! **[`BooleanError::refusal`] states each variant's class**: one variant
//! per class, and each arm that delegates to its payload or splits on it,
//! on both sides of the split. Red where an arm is re-classed by hand, a
//! delegate stops reading its payload, or a split reads one side for both.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::ladder::{Aborts, Refusal};
use geom_core::{Band, Indeterminate, MarginDiag};

use super::{
    BooleanError, Coincide, DeclarationRead, EdgeInBand, LineUnread, Operand, SectorRead, ShellOpen,
};
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey, LoopKey, ShellKey, VertexKey};
use crate::finish::standing_tests::{definite, in_band, narrow_zero};
use crate::solid_contain::PointInSolidError;

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

fn diag() -> Indeterminate {
    Indeterminate {
        margin: MarginDiag::value(5e-9),
        band: band(),
        predicate: geom_core::test_support::StandIn::Reading.erased(),
        terminal_sliver: false,
    }
}

#[test]
fn each_class_and_each_delegate_reads_as_its_doc_states() {
    let (op, face, edge, vertex) = (
        Operand::A,
        FaceKey::default(),
        EdgeKey::default(),
        VertexKey::default(),
    );
    let fixed: [(&str, BooleanError, Result<Refusal, Aborts>); 22] = [
        (
            "an escalation",
            BooleanError::escalated_on(
                super::BooleanDecision::Coincidence(Coincide::Sectors, DeclarationRead::Moot),
                diag(),
            ),
            Ok(Refusal::Margin(diag())),
        ),
        (
            "an operand gate in band",
            BooleanError::CoplanarNeighbours {
                operand: op,
                faces: [face, face],
                offset: diag(),
            },
            Ok(Refusal::Margin(diag())),
        ),
        (
            "an apex in band",
            BooleanError::CrossingAtConeApex {
                operand: op,
                face,
                edge,
                band: band(),
            },
            Ok(Refusal::InBand),
        ),
        (
            "an arm not built",
            BooleanError::TangencyUnsupported,
            Ok(Refusal::Limit),
        ),
        (
            "a face kind with no arm",
            BooleanError::CurvedBooleanUnsupported {
                operand: op,
                face,
                kind: geom::SurfaceKind::Torus,
            },
            Ok(Refusal::Limit),
        ),
        (
            "a root finder's frontier",
            BooleanError::SplineCrossingUnsettled {
                operand: op,
                edge,
                face,
                face_of: Operand::B,
                why: geom_brep::roots::Unsettled::Floor,
            },
            Ok(Refusal::Unsettled),
        ),
        (
            "a kernel fault",
            BooleanError::ClassificationInvariant { what: "t" },
            Err(Aborts),
        ),
        (
            "an invalid input",
            BooleanError::InvalidInput {
                operand: op,
                what: "t",
            },
            Err(Aborts),
        ),
        (
            "no first in-band witness",
            BooleanError::ShellWitnessExhausted {
                operand: op,
                shell: ShellKey::default(),
                on_boundary: 0,
                in_band: 0,
                open: ShellOpen::Witnesses(None),
            },
            Ok(Refusal::InBand),
        ),
        (
            "a join margin",
            BooleanError::JoinUndecided(crate::edge_join::JoinUndecided {
                vertex,
                reading: crate::edge_join::JoinReading::Regularity(diag()),
            }),
            Ok(Refusal::Margin(diag())),
        ),
        (
            "a bound along the line",
            line(LineUnread::Along),
            Ok(Refusal::Limit),
        ),
        (
            "a line's faces unplaced",
            line(LineUnread::Unplaced),
            Ok(Refusal::InBand),
        ),
        (
            "an edge too near the line for its tangent",
            line(LineUnread::EdgeByLine),
            Ok(Refusal::InBand),
        ),
        (
            "a line's faces giving no reference",
            line(LineUnread::NoReference),
            Ok(Refusal::Limit),
        ),
        ("a vertex read twice", twice(false), Ok(Refusal::Limit)),
        (
            "a vertex read twice, an edge in band",
            twice(true),
            Ok(Refusal::InBand),
        ),
        (
            "a fitted edge undescribed",
            undescribed(true),
            Ok(Refusal::Limit),
        ),
        ("an edge undescribed", undescribed(false), Err(Aborts)),
        (
            "an edge undescribed, its faces' angle in band",
            uncertified(geom_brep::CertCheck::Transversality),
            Ok(Refusal::Margin(diag())),
        ),
        (
            "an edge undescribed, a bound on its faces' angle not clearing",
            uncertified(geom_brep::CertCheck::TransversalityTube),
            Ok(Refusal::Unsettled),
        ),
        (
            "an exact edge undescribed, its residual in band",
            uncertified(geom_brep::CertCheck::MappedSource),
            Err(Aborts),
        ),
        (
            "an edge in a face, a defect",
            in_face(super::slit::EdgeInFaceGap::Crossed),
            Err(Aborts),
        ),
    ];
    for (label, error, want) in fixed {
        assert_eq!(error.refusal(), want, "{label}");
    }
    let unsettled = |why| BooleanError::SplineCrossingUnsettled {
        operand: op,
        edge,
        face,
        face_of: Operand::B,
        why,
    };
    let out = geom_brep::SpanCap::Halvings.ran_out();
    let spent = unsettled(geom_brep::roots::Unsettled::Spent(out)).to_string();
    assert!(spent.contains(&out.to_string()), "the cap is said: {spent}");
    let section = |source| -> BooleanError { crate::JoinError::Section { face, source }.into() };
    let more: [(&str, BooleanError, Result<Refusal, Aborts>); 15] = [
        (
            "a result no model represents, non-manifold",
            BooleanError::NonManifoldResult {
                a_vertex: vertex,
                b_vertices: [vertex; 2],
            },
            Err(Aborts),
        ),
        (
            "a result no model represents, unbounded",
            BooleanError::UnrepresentableResult,
            Err(Aborts),
        ),
        (
            "a chord with no finite length, past the format's scale",
            BooleanError::NonFiniteSectorChord { vertex, face },
            Ok(Refusal::Limit),
        ),
        (
            "a chart image that refused, not yet split",
            BooleanError::JoinUndecided(crate::edge_join::JoinUndecided {
                vertex,
                reading: crate::edge_join::JoinReading::ChartClass(
                    geom_brep::IsoFamilyRefusal::Image(
                        geom_brep::PcurveCertifyError::UnsupportedChart {
                            chart: geom::SurfaceKind::Torus,
                        },
                    ),
                ),
            }),
            Err(Aborts),
        ),
        (
            "a line's faces read against each other within the tolerance",
            line(LineUnread::Contradicted),
            Ok(Refusal::InBand),
        ),
        (
            "a meeting in band of a cone's apex",
            unsettled(geom_brep::roots::Unsettled::AtApex),
            Ok(Refusal::InBand),
        ),
        (
            "a meeting at a spline's crease, not yet split",
            unsettled(geom_brep::roots::Unsettled::Crease),
            Err(Aborts),
        ),
        (
            "a line along a cone's generator",
            unsettled(geom_brep::roots::Unsettled::Degenerate),
            Ok(Refusal::Limit),
        ),
        (
            "a walk out of a cap",
            unsettled(geom_brep::roots::Unsettled::Spent(out)),
            Ok(Refusal::Unsettled),
        ),
        (
            "a walk past its budget",
            unsettled(geom_brep::roots::Unsettled::Exhausted),
            Ok(Refusal::Unsettled),
        ),
        (
            "a germ's spline component walked past its budget",
            crate::JoinError::SectionUnwalked(geom::PieceWalkRefusal::Exhausted).into(),
            Ok(Refusal::Unsettled),
        ),
        (
            "a join's mixed cause",
            crate::JoinError::UnpairedLooseEnds { count: 2 }.into(),
            Err(Aborts),
        ),
        (
            "a section table's carrier in band, by its margin",
            section(geom_brep::SectionError::Carrier(
                geom::EllipseInvalid::Frame(geom_core::OrthonormalizeError {
                    axis: geom_core::OrthoAxis::V,
                    error: geom_core::UnitVec3Error::Escalated(diag()),
                }),
            )),
            Ok(Refusal::Margin(diag())),
        ),
        (
            "a section table's operand guard, mixed",
            section(geom_brep::SectionError::DegenerateOperand { what: "a guard" }),
            Err(Aborts),
        ),
        (
            "a section table asked of the wrong pair",
            section(geom_brep::SectionError::WrongLane { expected: "a pair" }),
            Err(Aborts),
        ),
    ];
    for (label, error, want) in more {
        assert_eq!(error.refusal(), want, "{label}");
    }
    let faces = [face, face];
    assert_eq!(
        BooleanError::TouchesItself {
            operand: op,
            record: Some(0),
            faces,
        }
        .refusal(),
        Ok(Refusal::Limit),
        "an area self-touch inside one shell, not read yet"
    );
    assert_eq!(
        BooleanError::SolidsOverlap {
            operand: op,
            solids: [crate::SolidKey::default(); 2],
            unread: None,
        }
        .refusal(),
        Ok(Refusal::Limit),
        "a meet that holds one shell with two pieces, not built yet"
    );
    let touch = |finding, met| BooleanError::JoinedTouchUnsettled {
        operand: op,
        solids: [crate::SolidKey::default(); 2],
        faces,
        finding: Box::new(finding),
        met,
    };
    assert_eq!(
        touch(
            crate::ValidationError::UnrecordedContact {
                contact: crate::CensusContact::VertexVertex {
                    a: crate::VertexKey::default(),
                    b: crate::VertexKey::default(),
                },
                witness: String::new(),
                margin: None,
            },
            None
        )
        .refusal(),
        Ok(Refusal::Limit),
        "a touch between two pieces that no Boolean records, not built yet"
    );
    // Where the census could not decide, the refusal is in band, until the finish has
    // a point at which the two meet: that no tolerance moves.
    for (met, standing) in [
        (None, Refusal::InBand),
        (Some("a point of each".to_owned()), Refusal::Limit),
    ] {
        let undecided = crate::ValidationError::CensusEscalated {
            a: crate::EntityId::Face(face),
            b: crate::EntityId::Face(face),
            cause: diag(),
        };
        let what = format!("met: {met:?}");
        assert_eq!(touch(undecided, met).refusal(), Ok(standing), "{what}");
    }
    assert_eq!(
        BooleanError::ToolSeatUnread {
            record: 0,
            cells: faces.map(super::Cell::Face),
        }
        .refusal(),
        Ok(Refusal::Limit),
        "a cut by a tool whose pieces meet other than over a planar area, not built yet"
    );
    let crease = |reading| BooleanError::NormalAtSplineCrease {
        operand: op,
        face,
        band: band(),
        reading,
    };
    assert_eq!(
        crease(Err(diag())).refusal(),
        Ok(Refusal::Margin(diag())),
        "a crease in band is ranked by its margin"
    );
    assert_eq!(
        crease(Ok(MarginDiag::value(0.0))).refusal(),
        Ok(Refusal::Limit),
        "a crease decided zero is a limit"
    );
    assert_eq!(
        in_face(super::slit::EdgeInFaceGap::Tangent).refusal(),
        Ok(Refusal::Limit),
        "an edge in a face, a parting not built"
    );
    // The delegates read their payload's own standing.
    let solid = PointInSolidError::ZeroVolumeBody;
    assert_eq!(
        BooleanError::Containment(solid.clone()).refusal(),
        solid.refusal(),
        "the solid door's refusal"
    );
    assert_eq!(
        BooleanError::ShellWitnessExhausted {
            operand: op,
            shell: ShellKey::default(),
            on_boundary: 0,
            in_band: 1,
            open: ShellOpen::Witnesses(Some(solid.clone())),
        }
        .refusal(),
        solid.refusal(),
        "a first in-band witness"
    );
    let contain = super::ContainError::EmptyLoop(LoopKey::default());
    assert_eq!(
        BooleanError::PointInFaceRefused {
            operand: op,
            face,
            refusal: contain.clone(),
        }
        .refusal(),
        contain.refusal(),
        "the face door's refusal"
    );
    // A gate refusal stands as its findings do
    // ([`crate::NotFinished::refusal`]): in band typed by its margin,
    // Zero-unbuilt unbuilt (row 2), a definite finding beside them a fault.
    let gate = |findings| {
        BooleanError::ResultInvalid {
            findings: crate::NotFinished::new(findings),
        }
        .refusal()
    };
    assert!(matches!(in_band().refusal(), Ok(Refusal::Margin(_))));
    assert_eq!(
        gate(vec![in_band()]),
        in_band().refusal(),
        "a gate refusal in band, ranked by its finding's margin"
    );
    assert_eq!(
        gate(vec![narrow_zero()]),
        Ok(Refusal::Limit),
        "a gate refusal within the zero, unbuilt"
    );
    assert_eq!(
        gate(vec![in_band(), definite()]),
        Err(Aborts),
        "a definite finding beside one in band"
    );
}

fn line(why: LineUnread) -> BooleanError {
    BooleanError::LineMaterialUnread {
        a_vertex: VertexKey::default(),
        b_vertex: VertexKey::default(),
        why,
    }
}

fn twice(in_band: bool) -> BooleanError {
    BooleanError::VertexReadTwice {
        operand: Operand::A,
        vertex: VertexKey::default(),
        reads: [SectorRead::Pair(VertexKey::default()); 2],
        in_band: in_band.then_some(EdgeInBand {
            edge: HalfEdgeKey::default(),
            face: None,
            predicate: None,
        }),
    }
}

fn undescribed(fitted: bool) -> BooleanError {
    BooleanError::EdgeUndescribed {
        edge: EdgeKey::default(),
        failure: crate::merge_faces::EdgeDescribeFailure::NotWalkable,
        cause: None,
        fitted,
    }
}

/// An edge on an exact carrier whose description `check` could not decide.
fn uncertified(check: geom_brep::CertCheck) -> BooleanError {
    refused_exactly(geom_brep::CertifyError::Escalated {
        check,
        sample: geom_brep::certify::NOT_A_SAMPLE,
        cause: diag(),
    })
}

/// An edge on an exact carrier whose description refused with `error`.
fn refused_exactly(error: geom_brep::CertifyError) -> BooleanError {
    BooleanError::EdgeUndescribed {
        edge: EdgeKey::default(),
        failure: crate::merge_faces::EdgeDescribeFailure::Intersection,
        cause: Some(Box::new(crate::EulerOpError::DescriptionUncertified {
            edge: crate::EdgeSubject::Keyed(EdgeKey::default()),
            error,
        })),
        fitted: false,
    }
}

/// **An undescribed edge's ending blames what was measured**: its faces'
/// angle, measured in band at a point, names the angle's lever; a bound on
/// that angle that would not clear is the kernel's limit, and shows
/// nothing of the faces; a residual measured on an exact carrier is the
/// kernel's defect.
#[test]
fn an_undescribed_edges_ending_blames_what_was_measured() {
    let ending = |check| uncertified(check).render(geom_brep::recourse::Reading::Build);
    let angle = ending(geom_brep::CertCheck::Transversality);
    assert!(angle.contains("cross at a clearer angle"), "{angle}");
    let bound = ending(geom_brep::CertCheck::TransversalityTube);
    assert!(bound.ends_with(geom_core::KERNEL_LIMIT_RECOURSE), "{bound}");
    let residual = ending(geom_brep::CertCheck::MappedSource);
    assert!(
        residual.ends_with(geom_core::KERNEL_DEFECT_ENDING),
        "{residual}"
    );
}

/// **A refusal that measures no miss of an exact carrier blames none**:
/// limb 2's kernel limit ends in its own story, a lane not written yet in
/// "not yet", and an undecided read of the SSI door's own that is no
/// limb's in its ending there; each stands as it ends. A refusal that is
/// no decision's and has no ending of its own is the kernel's defect. Red
/// with any of the first three taken as a defect because the carrier is
/// exact.
#[test]
fn a_refusal_that_measures_no_miss_blames_no_exact_carrier() {
    use geom_brep::{AnalyticRung3Refusal, BoundStop, CertifyError};
    let said = |error: &BooleanError| error.render(geom_brep::recourse::Reading::Build);
    let limit = refused_exactly(CertifyError::AnalyticRung3(
        AnalyticRung3Refusal::KernelLimit {
            operand: geom::SurfaceKind::Torus,
            bound: 3e-6,
            margin: diag().margin,
            stop: BoundStop::Stall,
            width: 1e-9,
            extent: 1.0,
        },
    ));
    assert!(
        said(&limit).contains("stopped lowering the bound")
            && said(&limit).ends_with(geom_core::KERNEL_LIMIT_RECOURSE),
        "{limit}"
    );
    assert_eq!(limit.refusal(), Ok(Refusal::Unsettled));
    let unwritten = refused_exactly(CertifyError::NoGeneralLane {
        chart: geom::SurfaceKind::Torus,
        carrier: geom::CurveKind::Ellipse,
        gap: geom_brep::LaneGap::Unwritten,
    });
    assert!(
        said(&unwritten).ends_with(geom_core::NOT_YET_ENDING),
        "{unwritten}"
    );
    assert_eq!(unwritten.refusal(), Ok(Refusal::Limit));
    let walk = refused_exactly(CertifyError::Unimplemented);
    assert!(
        said(&walk).ends_with(geom_core::KERNEL_DEFECT_ENDING),
        "{walk}"
    );
    assert_eq!(walk.refusal(), Err(geom_core::ladder::Aborts));
}

/// **The Boolean arms an import's join reaches name the file at the import
/// door**, by the rule the at-rest gate's findings are held to there
/// (`test_support_samples::doors::DoorTexts::problems`).
#[test]
fn an_imports_join_refusals_name_the_file() {
    let mut texts = Vec::new();
    crate::test_support_samples::doors::read(
        "join",
        [
            BooleanError::JoinDesync { what: "w" },
            BooleanError::EdgeUndescribed {
                edge: EdgeKey::default(),
                failure: crate::merge_faces::EdgeDescribeFailure::Intersection,
                cause: None,
                fitted: false,
            },
        ],
        &mut texts,
    );
    for read in &texts {
        assert_eq!(read.problems(), Vec::<String>::new());
        assert!(read.names_the_file(), "{}: {}", read.label, read.file);
    }
}

fn in_face(gap: super::slit::EdgeInFaceGap) -> BooleanError {
    BooleanError::EdgeInFace {
        edge: EdgeKey::default(),
        face: FaceKey::default(),
        gap,
    }
}

/// **The pierce pass ranks A's pierces, then B's**, through the pass's
/// own pieces: each read's refusal is its rung by its own standing
/// ([`super::pierce_rung`]), each operand's reads one climb, and the two
/// runs ranked by [`super::pierces_refused`]. Red where B is not read
/// once A kept a refusal, where the runs are ranked B first, or where a
/// limit stops the pass as an abort.
#[test]
fn the_pierce_pass_ranks_a_then_b() {
    use geom_core::ladder::{Answering, Evidence, climb_evidence};
    let climb = |errors: Vec<BooleanError>| -> Result<Evidence<BooleanError>, BooleanError> {
        match climb_evidence(Answering::First, errors, super::pierce_rung) {
            Ok((_, aborted)) => Err(aborted),
            Err(kept) => Ok(kept),
        }
    };
    let pass = |a: Vec<BooleanError>, b: Vec<BooleanError>| {
        super::pierces_refused(climb(a).expect("A's reads abort nothing"), || climb(b))
    };
    let in_band = || BooleanError::CrossingAtConeApex {
        operand: Operand::A,
        face: FaceKey::default(),
        edge: EdgeKey::default(),
        band: band(),
    };
    let limit = || BooleanError::TangencyUnsupported;
    let other_limit = || BooleanError::CurvedBooleanUnsupported {
        operand: Operand::B,
        face: FaceKey::default(),
        kind: geom::SurfaceKind::Torus,
    };
    let abort = || BooleanError::ClassificationInvariant { what: "b" };
    assert!(
        matches!(
            pass(vec![in_band()], vec![limit()]),
            Err(BooleanError::TangencyUnsupported)
        ),
        "B is read once A kept a refusal, and its limit outranks A's reading in band"
    );
    assert!(
        matches!(
            pass(vec![limit()], vec![abort()]),
            Err(BooleanError::ClassificationInvariant { what: "b" })
        ),
        "a limit A kept does not stop the pass: B's abort ends it"
    );
    assert!(
        matches!(
            pass(vec![limit()], vec![other_limit()]),
            Err(BooleanError::TangencyUnsupported)
        ),
        "of two limits, A's is reported"
    );
    assert!(
        matches!(
            pass(vec![in_band(), limit()], Vec::new()),
            Err(BooleanError::TangencyUnsupported)
        ),
        "A's later limit outranks its earlier reading in band"
    );
    assert!(
        matches!(
            climb(vec![limit(), abort()]),
            Err(BooleanError::ClassificationInvariant { .. })
        ),
        "an abort in A's reads ends A's run"
    );
    assert!(
        super::pierces_refused(Evidence::default(), || -> Result<_, BooleanError> {
            panic!("B is read after A's pierces are minted, not here")
        })
        .is_ok(),
        "nothing kept: the pass goes on"
    );
    // At the pass's call ([`super::pierces_refused_after`]): after A's
    // reads kept a refusal, B's are read, and only B's; after B's, none.
    let kept_in_band = || climb(vec![in_band()]).expect("A's reads abort nothing");
    let asked = core::cell::RefCell::new(Vec::new());
    let read = |later: Operand| {
        asked.borrow_mut().push(later);
        climb(vec![limit()])
    };
    assert!(
        matches!(
            super::pierces_refused_after(Operand::A, kept_in_band(), read),
            Err(BooleanError::TangencyUnsupported)
        ),
        "after A's reads, B's limit outranks A's reading in band"
    );
    assert_eq!(*asked.borrow(), [Operand::B], "B's reads, once");
    assert!(
        matches!(
            super::pierces_refused_after(Operand::B, kept_in_band(), |_| -> Result<_, _> {
                panic!("nothing is read after B's pierces")
            }),
            Err(BooleanError::CrossingAtConeApex { .. })
        ),
        "after B's reads, its own refusal"
    );
}

/// **A face's normal that aborted a Boolean reading is answered by its
/// row** ([`BooleanError::of_aborted_normal`], which takes the abort
/// alone): the point off the surface, a kernel fault, is the invariant
/// the caller names.
#[test]
fn an_aborted_normal_is_answered_by_its_row() {
    use crate::face_normal::NormalAbort;
    let fault = BooleanError::of_aborted_normal(NormalAbort::KernelFault, "off");
    assert!(
        matches!(fault, BooleanError::ClassificationInvariant { what: "off" }),
        "a kernel fault: {fault:?}"
    );
}

/// **A face door refusal ends on its containment finding's own lever**: a
/// point at a cap's arc end clear of its corners, at a band finer than
/// the gap, is the containment door's finding
/// (`contain::tests::a_point_at_an_arc_end_clear_of_its_corners_is_a_finding`),
/// and the Boolean's `PointInFaceRefused` carrying it reads the arc end's
/// recourse at a build, as the finding itself does.
#[test]
fn a_point_in_face_refusal_ends_on_the_containment_findings_lever() {
    let tol = geom_core::Tol::witness();
    let off = Band::linear(tol).unwrap().zero() / 2.0;
    let fine = Band::new(off / 50.0, off / 5.0).unwrap();
    let (body, cap, end) = crate::test_support_fixtures::half_disc_cap(off, tol);
    let got = crate::contain::contfp(&body, cap, geom_core::Vec3::unit_z(), end, fine);
    let Err(refusal @ crate::contain::ContainError::ArcEndClearOfCorners(_)) = got else {
        panic!("the finding: {got:?}");
    };
    let text = BooleanError::PointInFaceRefused {
        operand: Operand::A,
        face: cap,
        refusal,
    }
    .render(geom_brep::recourse::Reading::Build);
    assert!(
        text.ends_with(&format!(
            "Recourse: {}",
            crate::contain::placement_lever(Some(crate::contain::ContainDecision::ArcEnd))
        )),
        "{text}"
    );
}

/// **A boundary walk that lost its face is the classification invariant**
/// the walk names (`crate::face_boundary::FaceBoundaryError`), in its own
/// words, whichever boolean lane walked it.
#[test]
fn a_lost_boundary_face_is_the_classification_invariant() {
    let lost = crate::face_boundary::FaceBoundaryError::FaceLost;
    assert!(matches!(
        BooleanError::from(lost),
        BooleanError::ClassificationInvariant { what } if what == lost.what()
    ));
}
