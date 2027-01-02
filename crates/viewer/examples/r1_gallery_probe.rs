//! **The REAL gallery, opened through the viewer's typed doors — and
//! asserted on** (GUI-4 acceptance, the render-lane half).
//!
//! The exit-demo walk (`tests/assembly_walk.rs`) drives a
//! gallery-SHAPED fixture built in-crate, because the tour lives
//! outside the workspace and a `viewer` test cannot depend on it; its
//! module doc carries the argument. This example closes the gap from
//! the outside: it takes a directory the tour's `gallery` mode wrote,
//! opens every `.pncad` in it (and in `assembly/`) through
//! `SessionOp::Open`, and CHECKS, per document:
//!
//! - the open succeeds and every node row evaluates `Ok`, or is a
//!   `new_space()`'s `NoResult` row (the resolver, on the real store);
//! - per instance the picture draws, hide takes visible effect (the
//!   drawn triangle count moves) or refuses typed — never
//!   accepted-and-inert (the M1 class, measured on exactly this
//!   directory when it shipped); an instance an operation reads as a
//!   body is not drawn, and its hide is the state of its toggle;
//! - per eligible instance, a committed probe marks at least one
//!   drawn part distinct — same rule, other op.
//!
//! Any violation prints and the process exits nonzero, so the
//! render-lane step that runs it is a real verdict. It stays an
//! EXAMPLE (not a test) because its input exists only where
//! `demo-tour gallery <dir>` ran first:
//!
//! ```text
//! cargo run --manifest-path demos/tour/Cargo.toml -- gallery /tmp/gal
//! cargo run -p viewer --example r1_gallery_probe -- /tmp/gal
//! ```

/// The pick index for the session's landed evaluation, at this probe's
/// own coarse δ — the gallery is all planes, and nothing here reads a
/// facet count.
///
/// This probe cannot reach `tests/common`'s door (an example is not a
/// test target), so the construction lives here once rather than at
/// each reader below.
fn probe_index(session: &viewer::session::DocSession) -> Option<viewer::pickindex::PickIndex> {
    let (doc, eval) = session.landed_pair()?;
    let generation = session.landed_generation()?;
    let delta = viewer::scene::DisplayTolerance::new(1.0e-3).ok()?;
    viewer::pickindex::PickIndex::build(
        doc,
        eval,
        viewer::pickindex::PictureKey::of(generation, delta, viewer::world::Shown::none()),
        session.tol(),
    )
    .ok()
}

/// The drawn triangle count under the session's current display view,
/// or `None` when the scene will not build.
fn index_triangles(session: &viewer::session::DocSession) -> Option<usize> {
    let index = probe_index(session)?;
    Some(
        index
            .scene_for(&session.display_view())
            .ok()?
            .stats()
            .triangles,
    )
}

/// How many drawn parts carry the probe marking.
fn probe_parts(session: &viewer::session::DocSession) -> Option<usize> {
    let index = probe_index(session)?;
    Some(
        index
            .scene_for(&session.display_view())
            .ok()?
            .stats()
            .probe_parts,
    )
}

fn main() {
    let dir = match std::env::args().nth(1) {
        Some(d) => std::path::PathBuf::from(d),
        None => {
            eprintln!("usage: r1_gallery_probe <gallery-dir>");
            std::process::exit(2);
        }
    };
    let tol = pncad::tolerance::try_witness().unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1)
    });
    let mut files: Vec<std::path::PathBuf> = Vec::new();
    for root in [dir.clone(), dir.join("assembly")] {
        let Ok(entries) = std::fs::read_dir(&root) else {
            continue;
        };
        let mut here: Vec<std::path::PathBuf> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "pncad"))
            .collect();
        here.sort();
        files.append(&mut here);
    }
    println!("gallery {} — {} document(s)", dir.display(), files.len());
    // An empty directory is a broken invocation, not a green run.
    let mut violations: Vec<String> = if files.is_empty() {
        vec!["no .pncad documents found — was the gallery generated?".to_owned()]
    } else {
        Vec::new()
    };

    for path in files {
        let mut session = viewer::session::DocSession::inline(
            pncad::document::Doc::empty_derived("r1-gallery-boot", tol),
            tol,
        );
        let outcome = session.perform(viewer::session::SessionOp::Open(path.clone()));
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if let Some(refusal) = outcome.refusal {
            violations.push(format!("{name}: OPEN REFUSED — {refusal}"));
            continue;
        }
        session.pump();
        let rows = session.node_rows();
        let instances: Vec<_> = rows
            .iter()
            .filter(|r| r.spoken.kind() == Some("Instance"))
            .collect();
        let failed: Vec<_> = rows
            .iter()
            .filter(|r| {
                !matches!(
                    r.status,
                    viewer::nodes::RowStatus::Ok | viewer::nodes::RowStatus::NoResult
                )
            })
            .collect();
        println!(
            "  {name}: {} row(s), {} instance(s), {} not-ok",
            rows.len(),
            instances.len(),
            failed.len()
        );
        for row in &failed {
            violations.push(format!(
                "{name}: node {} is {:?} — the real gallery must resolve clean",
                row.id, row.status
            ));
        }
        // The G3 items, per instance: a drawn instance's hide takes
        // effect or refuses typed; a committed probe marks something.
        // Never a silent no-op. (The baseline tessellation is paid only for
        // documents that HAVE instances — the part documents' cost
        // here is the open and the graph.)
        if instances.is_empty() {
            continue;
        }
        let baseline = index_triangles(&session);
        for row in &instances {
            let hide = session
                .perform(viewer::session::SessionOp::SetBodyOn {
                    node: row.id,
                    on: false,
                })
                .refusal;
            match hide {
                None => {
                    let after = index_triangles(&session);
                    println!(
                        "      node {}: hide accepted, drawn triangles {baseline:?} -> {after:?}",
                        row.id
                    );
                    let drawn = viewer::world::is_drawn(
                        session.committed_doc(),
                        &session.run_standing(),
                        row.id,
                    );
                    if drawn && after == baseline {
                        violations.push(format!(
                            "{name}: node {} hide ACCEPTED BUT DREW NOTHING DIFFERENT",
                            row.id
                        ));
                    }
                    if !drawn && after != baseline {
                        violations.push(format!(
                            "{name}: node {} is not drawn, yet its hide CHANGED THE PICTURE",
                            row.id
                        ));
                    }
                    session.perform(viewer::session::SessionOp::SetBodyOn {
                        node: row.id,
                        on: true,
                    });
                }
                Some(refusal) => {
                    println!("      node {}: hide refused typed — {refusal}", row.id);
                }
            }
            if session
                .perform(viewer::session::SessionOp::BeginFreeMove { node: row.id })
                .refusal
                .is_none()
            {
                session.perform(viewer::session::SessionOp::PreviewFreeMove {
                    node: row.id,
                    frame: pncad::geom_core::RigidMotion::translation(pncad::geom_core::Vec3::new(
                        0.5, 0.0, 0.0,
                    ))
                    .into(),
                });
                session.perform(viewer::session::SessionOp::CommitFreeMove { node: row.id });
                let marked = probe_parts(&session);
                println!(
                    "      node {}: free-move committed, scene probe_parts={marked:?}",
                    row.id
                );
                if marked == Some(0) {
                    violations.push(format!(
                        "{name}: node {} probe COMMITTED BUT MARKED NOTHING",
                        row.id
                    ));
                }
                // Discard the probe so the next instance's baseline is
                // clean.
                session.perform(viewer::session::SessionOp::BeginFreeMove { node: row.id });
                session.perform(viewer::session::SessionOp::PreviewFreeMove {
                    node: row.id,
                    frame: pncad::geom_core::RigidMotion::identity().into(),
                });
                session.perform(viewer::session::SessionOp::CommitFreeMove { node: row.id });
            } else {
                println!("      node {}: free-move refused typed", row.id);
            }
        }
        let mates = rows
            .iter()
            .filter(|r| r.spoken.kind() == Some("Mate"))
            .count();
        if mates > 0 {
            println!("      ({mates} authored mate node(s))");
        }
    }
    if violations.is_empty() {
        println!("gallery probe: OK");
    } else {
        for violation in &violations {
            eprintln!("VIOLATION: {violation}");
        }
        eprintln!("gallery probe: {} violation(s)", violations.len());
        std::process::exit(1);
    }
}
