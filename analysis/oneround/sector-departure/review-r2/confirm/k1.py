import sys
p=sys.argv[1]+"/crates/topo/src/census.rs"
s=open(p).read()
anchor="    /// **A declared pair whose planes cross definitely transverse at a\n"
assert s.count(anchor)==1
probe=r'''    /// REVIEW r2 CONFIRMING PROBE (K1): a unit-thick square block under a
    /// diamond block, the diamond's bottom face on the square's top face
    /// (declared), each of the diamond's four bottom vertices on the
    /// middle of a side of the square. One of them is moved `g` off its
    /// side, in the plane: inside the square (`g < 0`) or outside it.
    #[test]
    fn probe_k1_a_vertex_in_band_off_an_edge_of_a_clean_stack() {
        use crate::test_support_fixtures::{
            FaceGeometry, describe_as_intersections, identity_map, prism_ops,
        };
        let tol = Tol::witness();
        let eps = tol.eps();
        for k in [0.0, 0.3, -0.3, 0.6, -0.6, 0.9, -0.9, 3.0, -3.0, 30.0] {
            let g = k * eps;
            let mut body = Body::<f64>::new();
            let low = prism_ops(
                &mut body,
                &[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)],
                (-1.0, 0.0),
                identity_map,
                FaceGeometry::Certified,
                tol,
            );
            let high = prism_ops(
                &mut body,
                &[(1.0 + g, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)],
                (0.0, 1.0),
                identity_map,
                FaceGeometry::Certified,
                tol,
            );
            describe_as_intersections(&mut body, tol);
            let (fa, fb) = (low.seed.face, high.bottom.face);
            let mut said = Vec::new();
            for declared in [true, false] {
                let mut records = ContactRecords::default();
                if declared {
                    records.push(crate::Cited::new(
                        crate::Contact::of(crate::Cell::Face(fa), crate::Cell::Face(fb)).unwrap(),
                        crate::Cites::decided(0),
                    ));
                }
                let mut kinds: Vec<String> = match crate::validate_pseudomanifold(&body, &records, tol) {
                    Ok(_) => vec!["CLEAN".to_string()],
                    Err(errors) => errors
                        .iter()
                        .map(|e| match e {
                            ValidationError::CensusEscalated { cause } => {
                                format!("Escalated({})", cause.predicate.unwrap_or("?"))
                            }
                            ValidationError::UnrecordedContact { contact, .. } => {
                                let d = format!("{contact:?}");
                                format!("Unrecorded({})", d.split(|c: char| !c.is_alphanumeric()).next().unwrap_or(""))
                            }
                            other => {
                                let d = format!("{other:?}");
                                d.split(|c: char| !c.is_alphanumeric()).next().unwrap_or("").to_string()
                            }
                        })
                        .collect(),
                };
                kinds.sort();
                let mut counted: Vec<String> = Vec::new();
                for x in kinds {
                    match counted.last_mut() {
                        Some(last) if last.split(" x").next() == Some(x.as_str()) => {
                            let n: usize = last.rsplit(" x").next().and_then(|n| n.parse().ok()).unwrap_or(1);
                            *last = format!("{x} x{}", n + 1);
                        }
                        _ => counted.push(format!("{x} x1")),
                    }
                }
                said.push(format!("{}: {counted:?}", if declared { "declared" } else { "undeclared" }));
            }
            eprintln!("R2K1 g={k}eps {}", said.join(" | "));
        }
    }

'''
open(p,"w").write(s.replace(anchor,probe+anchor))
