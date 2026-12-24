//! **Whether an edge no arm covers grows into the blend asked for**
//! (`geom_brep::growth`): the blend battery's reading of a general edge.
//! A blend that cannot exist refuses with what is true of it. A fillet
//! that can, along a closed run of edges, is handed on for its band to be
//! fitted and carved ([`GrownRun`], `super::fitted`); any other that can
//! refuses as not built, as the arm table told it.

use geom::Surface;
use geom_brep::growth::{Grown, Growth, GrowthRefusal, StopKind, Stretch};
use geom_brep::{Convexity, FaceSense, ScalarLanes};
use geom_core::interval::middle_of;
use geom_core::{Band, Bounds, Decide, Interval, Margin, Point3, Sign, Size, Told};
use topo::{Body, EdgeKey, FaceKey, SurfaceKey, VertexKey};

use super::battery::{
    CHAIN_SAMPLES, Resolved, ball_side, carrier_of, extent_of, is_seam_vertex, resolve_link,
    rim_lists, smooth_run_out,
};
use super::build::fan_at;
use super::chain::Meet;
use super::naming::second_support_is_host;
use super::{
    BlendDecision, BlendError, BlendKind, BlendSite, ClassifiedMargin, GrowthEnd, UnbuiltEnd,
    Ungrown, UngrownWhy, classify_reported,
};

/// One edge of a run, its two supports in the run's order.
#[derive(Clone, Copy, Debug)]
pub(super) struct Part {
    pub(super) edge: EdgeKey,
    pub(super) faces: [FaceKey; 2],
    /// Its ends in the way the run goes.
    pub(super) ends: [VertexKey; 2],
    /// Whether the run goes along it as its carrier does.
    pub(super) forward: bool,
}

/// What two edges share where the ball rolls on from one to the next: the
/// supports, the material's side of each, and the side the ball is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Footing {
    pub(super) supports: [SurfaceKey; 2],
    pub(super) senses: [FaceSense; 2],
    pub(super) convexity: Convexity,
}

/// **A closed run of requested edges that grows into one fillet with no
/// closed form**: the verdict its carve is licensed by. Its first support
/// is the one a rim's host is ([`second_support_is_host`] over its
/// lowest-keyed edge), so the names its trims take do not hang on the
/// order of the request.
#[derive(Clone, Debug)]
pub(crate) struct GrownRun {
    /// What it grows into, at the size asked for.
    pub(super) growth: Growth,
    pub(super) footing: Footing,
    /// Its edges in order, the last ending where the first starts.
    pub(super) parts: Vec<Part>,
}

impl GrownRun {
    /// Whether `edge` is one of the run's.
    pub(super) fn holds(&self, edge: EdgeKey) -> bool {
        self.parts.iter().any(|p| p.edge == edge)
    }
}

/// `edge`'s footing and its faces, in the order of `like` where that
/// names the same two supports. `None` where it is no crease.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads no
// bracket, and carries the bound to the wedge fold that does
fn footing<T: topo::AtRestPolicy + Bounds>(
    body: &Body<T>,
    edge: EdgeKey,
    like: Option<[SurfaceKey; 2]>,
    band: Band,
) -> Option<(Footing, [FaceKey; 2])> {
    let (a, b) = topo::readback::edge_sides(body, edge).ok()?.faces();
    let read = |f: FaceKey| body.get_face(f).map(|d| (d.surface, d.sense));
    let ((sa, na), (sb, nb)) = (read(a)?, read(b)?);
    // One surface on both sides says nothing of where the two lie apart.
    if sa == sb {
        return None;
    }
    let turned = match like {
        Some([x, y]) if [sa, sb] == [y, x] => true,
        Some(like) if [sa, sb] != like => return None,
        _ => false,
    };
    let geom_brep::WedgeVerdict::Crease { convexity, .. } = topo::edge_wedge(body, edge, band)?
    else {
        return None;
    };
    let (supports, senses, faces) = if turned {
        ([sb, sa], [nb, na], [b, a])
    } else {
        ([sa, sb], [na, nb], [a, b])
    };
    Some((
        Footing {
            supports,
            senses,
            convexity,
        },
        faces,
    ))
}

/// **What the battery makes of a requested edge its arm table refused**:
/// the closed run it grows into a fillet with; or `unbuilt` itself, or,
/// where that says the pair has no arm and the edge grows into no such
/// blend, why.
///
/// A request that stops where the edge runs on smoothly is told that first,
/// as a chain that has an arm is: it is the request that is short, whatever
/// the edge grows into.
///
/// The edge is grown with the requested edges it runs on into over the same
/// two supports, since the ball rolls on through their vertices: a rim that
/// wall seams cut in three grows as the one closed path it is.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal
pub(super) fn told<T: topo::AtRestPolicy + Bounds>(
    body: &Body<T>,
    meets: &[Meet],
    edge: EdgeKey,
    unbuilt: BlendError,
    (size, kind, band): (Size<T>, BlendKind, Band),
) -> Result<GrownRun, BlendError> {
    let no_arm = matches!(
        unbuilt,
        BlendError::SpineUnsupported { .. } | BlendError::ChamferArmUnsupported { .. }
    );
    if !no_arm {
        return Err(unbuilt);
    }
    let Some((footing, parts)) = run(body, meets, edge, band) else {
        return Err(unbuilt);
    };
    if let Some(end) = stops_short(body, meets, &parts, (size, kind, band))? {
        return Err(BlendError::UnbuiltEnd(end));
    }
    let closed = parts
        .first()
        .zip(parts.last())
        .is_some_and(|(a, b)| a.ends[0] == b.ends[1]);
    let (footing, parts) = if closed {
        match standing(body, meets, &parts, band) {
            Some(standing) => standing,
            None => return Err(unbuilt),
        }
    } else {
        (footing, parts)
    };
    let Some(growth) = judged(body, footing, &parts, (size, kind, band)).transpose()? else {
        return Err(unbuilt);
    };
    // What is carved: a fillet's closed run, over supports the fit serves,
    // where the scalar holds the fit.
    let served = parts.first().is_some_and(|part| {
        part.faces.iter().all(|&f| {
            matches!(
                body.face_surface(f),
                Ok(Surface::Plane { .. } | Surface::Cylinder { .. } | Surface::Sphere { .. })
            )
        })
    });
    let carved =
        closed && served && matches!(kind, BlendKind::Fillet) && T::offset_fit_lane().is_some();
    if carved {
        Ok(GrownRun {
            growth,
            footing,
            parts,
        })
    } else {
        Err(unbuilt)
    }
}

/// The closed run `parts` read from its lowest-keyed edge, along that
/// edge's carrier, its first support the rim's host: one reading whatever
/// order the request names the edges in.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads no
// bracket, and carries the bound to the wedge fold that does
fn standing<T: topo::AtRestPolicy + Bounds>(
    body: &Body<T>,
    meets: &[Meet],
    parts: &[Part],
    band: Band,
) -> Option<(Footing, Vec<Part>)> {
    let lowest = parts.iter().map(|p| p.edge).min()?;
    let (mut footing, mut parts) = run(body, meets, lowest, band)?;
    let [a, b] = parts.first()?.faces.map(|f| {
        body.face_surface(f)
            .map(|s| matches!(s, Surface::Plane { .. }))
    });
    if second_support_is_host(a.ok()?, b.ok()?) {
        footing.supports.reverse();
        footing.senses.reverse();
        for part in &mut parts {
            part.faces.reverse();
        }
    }
    Some((footing, parts))
}

/// The edges among `meets`.
fn edges_of(meets: &[Meet]) -> impl Iterator<Item = EdgeKey> + '_ {
    meets.iter().filter_map(|m| match *m {
        Meet::Edge(e) => Some(e),
        Meet::Contact(_) => None,
    })
}

/// Where an open run ends at a vertex its edge runs on smoothly through:
/// the battery's own rule for a chain's end (`corner_at`). At a seam vertex
/// of a rim that `topo::query::rim_of` lists, that is
/// [`UnbuiltEnd::Seam`], whose recourse is that door; of any other rim, the
/// next edge of the rim is named, as at any smooth run-out.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads no
// bracket, and carries the bound to the link resolution that does
fn stops_short<T: topo::AtRestPolicy + Bounds>(
    body: &Body<T>,
    meets: &[Meet],
    run: &[Part],
    asked: (Size<T>, BlendKind, Band),
) -> Result<Option<UnbuiltEnd>, BlendError> {
    let (size, kind, band) = asked;
    let (Some(first), Some(last)) = (run.first(), run.last()) else {
        return Ok(None);
    };
    if first.ends[0] == last.ends[1] {
        return Ok(None);
    }
    for (part, vertex) in [(first, first.ends[0]), (last, last.ends[1])] {
        let Some(edges) = fan_at(body.edges_of_vertex(vertex)) else {
            continue;
        };
        // Another requested edge here makes it a corner, or a run that
        // goes on over other supports. A smooth one is no part of the
        // request: the battery leaves it as it is.
        let requested: Vec<EdgeKey> = edges_of(meets)
            .filter(|e| {
                edges.contains(e)
                    && !matches!(
                        resolve_link(body, *e, size, band, kind),
                        Ok(Resolved::Smooth(..))
                    )
            })
            .collect();
        if edges
            .iter()
            .any(|e| *e != part.edge && requested.contains(e))
        {
            continue;
        }
        if is_seam_vertex(body, &edges, |seed, arcs| rim_lists(body, seed, arcs)) {
            let next = edges.iter().copied().find(|&e| {
                e != part.edge
                    && topo::readback::edge_sides(body, e).is_ok_and(|sides| {
                        let (a, b) = sides.surfaces();
                        a != b
                    })
            });
            return Ok(Some(match next {
                Some(next) if !rim_lists(body, part.edge, &[next]) => UnbuiltEnd::RunOut {
                    vertex,
                    unrequested: next,
                    odd: None,
                },
                _ => UnbuiltEnd::Seam { vertex },
            }));
        }
        if edges.len() == 3 {
            let link = (part.edge, part.faces);
            let end = smooth_run_out(body, (vertex, &edges), link, &requested, asked)?;
            if end.is_some() {
                return Ok(end);
            }
        }
    }
    Ok(None)
}

/// The run's blend at its final size, `None` where the reading does not
/// apply: a run that ends where its supports touch, or a support with no
/// distance in closed form.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal
fn judged<T: topo::AtRestPolicy + Bounds>(
    body: &Body<T>,
    footing: Footing,
    run: &[Part],
    (size, kind, band): (Size<T>, BlendKind, Band),
) -> Option<Result<Growth, BlendError>> {
    let [sa, sb] = [0, 1].map(|i| body.face_surface(run[0].faces[i]).ok());
    let (sa, sb) = (sa?.value_view(), sb?.value_view());
    let sides = footing.senses.map(|s| ball_side(footing.convexity, s));
    let (first, last) = (run.first()?, run.last()?);
    let end_of = |part: &Part, at_end: bool| {
        let (carrier, t0, t1) = carrier_of(body, part.edge).ok()?;
        let t = if at_end == part.forward { t1 } else { t0 };
        let (p, d) = carrier.ders1(t);
        Some((p, if part.forward { d } else { -d }))
    };
    let (from, toward) = end_of(first, false)?;
    let (to, _) = end_of(last, true)?;
    let place = |p: Point3<T>| {
        Point3::new(
            p.x.without_tangent(),
            p.y.without_tangent(),
            p.z.without_tangent(),
        )
    };
    let closed = first.ends[0] == last.ends[1];
    let stretch = Stretch {
        from: place(from),
        toward: geom_core::Vec3::new(
            toward.x.without_tangent(),
            toward.y.without_tangent(),
            toward.z.without_tangent(),
        ),
        to: (!closed).then(|| place(to)),
    };
    let mut extent = 0.0;
    for part in run {
        let (carrier, t0, t1) = carrier_of(body, part.edge).ok()?;
        extent += middle_of(extent_of(&carrier, t0, t1).length());
    }
    let asked = geom_core::interval::certified_lo(size.get());
    let grown = match kind {
        BlendKind::Fillet => Grown::Ball,
        BlendKind::Chamfer => Grown::Flat,
    };
    let answer = <T as ScalarLanes>::grow(
        [&*sa, &*sb],
        sides,
        stretch,
        extent,
        (grown, size.get().without_tangent()),
        band,
    );
    // The edge of the run the place is nearest to, by the samples the
    // chain's other readings take.
    let nearest = |at: Point3<f64>| {
        run.iter()
            .filter_map(|part| {
                let (carrier, t0, t1) = carrier_of(body, part.edge).ok()?;
                (0..CHAIN_SAMPLES)
                    .map(|i| {
                        let p = carrier.eval(geom_brep::schedule_param(t0, t1, i, CHAIN_SAMPLES));
                        let d = [
                            middle_of(p.x) - at.x,
                            middle_of(p.y) - at.y,
                            middle_of(p.z) - at.z,
                        ];
                        d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
                    })
                    .reduce(f64::min)
                    .map(|d| (d, part))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(first, |(_, part)| part)
    };
    let refuse = |at: Point3<f64>, why: UngrownWhy| {
        BlendError::Ungrown(Box::new(Ungrown {
            meet: Meet::Edge(nearest(at).edge),
            kind,
            size: asked,
            at,
            why,
        }))
    };
    let length = |x: f64| Told::computed(&x, geom_core::Dimension::Length);
    // Each length is classified once, in certification arithmetic: positive
    // passes, and anything else definite refuses.
    let read = |decision: BlendDecision, length: Interval, at: Point3<f64>| {
        let site = BlendSite::edge(nearest(at).edge);
        let decided = classify_reported(site, decision, Margin::of(length), band)?;
        Ok(match decided.sign {
            Sign::Positive => None,
            Sign::Zero | Sign::Negative => {
                Some(ClassifiedMargin::of(decision.predicate(), decided, band))
            }
        })
    };
    let answer = match answer {
        Ok(growth) => {
            let folds = match kind {
                BlendKind::Fillet => BlendDecision::SpineRegularity,
                BlendKind::Chamfer => BlendDecision::SetbackFold,
            };
            let (chord, fold) = (growth.chord(), growth.fold());
            read(BlendDecision::ContactsApart, chord.least, chord.at)
                .and_then(|missed| match missed {
                    Some(margin) => Err(refuse(chord.at, UngrownWhy::ContactsMeet { margin })),
                    None => read(folds, fold.least, fold.at),
                })
                .and_then(|missed| match missed {
                    Some(margin) => Err(refuse(fold.at, UngrownWhy::Folds { margin })),
                    None => Ok(growth),
                })
        }
        Err(GrowthRefusal::NoDistance | GrowthRefusal::EndNotCrossed(_)) => return None,
        Err(GrowthRefusal::Undecided { grown, at }) => Err(refuse(
            at,
            UngrownWhy::Undecided {
                proved: length(grown),
            },
        )),
        Err(GrowthRefusal::Stops(stopped)) => {
            let faces = nearest(stopped.at).faces;
            let stop = match stopped.kind {
                StopKind::Pinched => GrowthEnd::BallDoesNotFit,
                StopKind::ContactsMeet => GrowthEnd::ContactsMeet,
                StopKind::Headroom(i) => GrowthEnd::Headroom { face: faces[i] },
                StopKind::FootRunsOut(i) => GrowthEnd::FootRunsOut { face: faces[i] },
            };
            let short = stopped.margin(Interval::from_bounds(asked, asked));
            match read(stop.decision(), short, stopped.at) {
                Ok(Some(margin)) => Err(refuse(
                    stopped.at,
                    UngrownWhy::Stops {
                        stop,
                        by: length(middle_of(stopped.size)),
                        margin,
                    },
                )),
                // A stop clear past the size asked for refutes nothing of
                // it, and `grow` hands none on.
                Ok(None) => Err(refuse(
                    stopped.at,
                    UngrownWhy::Undecided {
                        proved: length(asked),
                    },
                )),
                Err(in_band) => Err(in_band),
            }
        }
    };
    Some(answer)
}

/// The requested edges `edge` runs on into over its own two supports, in
/// order along the path, `edge` among them; and what they share. Closed
/// where the last ends where the first starts.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads no
// bracket, and carries the bound to the wedge fold that does
fn run<T: topo::AtRestPolicy + Bounds>(
    body: &Body<T>,
    meets: &[Meet],
    edge: EdgeKey,
    band: Band,
) -> Option<(Footing, Vec<Part>)> {
    let (shared, faces) = footing(body, edge, None, band)?;
    let (start, end) = body.edge_vertices(edge)?;
    let mut run = vec![Part {
        edge,
        faces,
        ends: [start, end],
        forward: true,
    }];
    let mut others: Vec<EdgeKey> = edges_of(meets).filter(|e| *e != edge).collect();
    // On from the end first, then back from the start.
    for back in [false, true] {
        loop {
            let (first, last) = (run.first()?.ends[0], run.last()?.ends[1]);
            if first == last {
                return Some((shared, run));
            }
            let at = if back { first } else { last };
            // Where more than two edges of the pair meet, its two surfaces
            // touch and the path has no one way on.
            if ends_on_the_pair(body, at, shared.supports) != Some(2) {
                break;
            }
            let next = others.iter().enumerate().find_map(|(i, &e)| {
                let (a, b) = body.edge_vertices(e)?;
                // Forward where the edge is walked as its carrier runs:
                // out of `at` going on, into it going back.
                let (near, far) = if back { (b, a) } else { (a, b) };
                let (forward, ends) = if near == at {
                    (true, [a, b])
                } else if far == at {
                    (false, [b, a])
                } else {
                    return None;
                };
                // question-mark: which — the one other edge of the pair at this vertex
                // (`ends_on_the_pair`), and what it reads is that it does not go on.
                let (footing, faces) = footing(body, e, Some(shared.supports), band)?;
                (footing == shared).then_some((
                    i,
                    Part {
                        edge: e,
                        faces,
                        ends,
                        forward,
                    },
                ))
            });
            let Some((i, part)) = next else {
                break;
            };
            others.swap_remove(i);
            if back {
                run.insert(0, part);
            } else {
                run.push(part);
            }
        }
    }
    Some((shared, run))
}

/// How many ends of edges between the two `supports` meet at `vertex`, a
/// closed edge's two among them; `None` where the vertex does not resolve.
fn ends_on_the_pair<T: Decide>(
    body: &Body<T>,
    vertex: VertexKey,
    supports: [SurfaceKey; 2],
) -> Option<usize> {
    let [p, q] = supports;
    let mut ends = 0;
    for e in fan_at(body.edges_of_vertex(vertex))? {
        let (a, b) = topo::readback::edge_sides(body, e).ok()?.surfaces();
        if [a, b] == [p, q] || [a, b] == [q, p] {
            let (start, end) = body.edge_vertices(e)?;
            ends += usize::from(start == vertex) + usize::from(end == vertex);
        }
    }
    Some(ends)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod rows {
    use super::*;

    /// Two edges are one run only over the same stored surfaces, with the
    /// material on the same side of each, and rounding the same way.
    #[test]
    fn a_run_goes_on_over_one_footing_alone() {
        let block = crate::test_support::cube::<f64>(1.0, geom_core::Tol::witness());
        let mut keys = block.faces().map(|(_, f)| f.surface);
        let [a, b, c] = [(); 3].map(|()| keys.next().unwrap());
        let along = FaceSense::ALONG;
        let on = |supports, senses, convexity| Footing {
            supports,
            senses,
            convexity,
        };
        let here = on([a, b], [along; 2], Convexity::Convex);
        assert!(here == on([a, b], [along; 2], Convexity::Convex));
        for other in [
            on([a, c], [along; 2], Convexity::Convex),
            on([a, b], [along, along.reversed()], Convexity::Convex),
            on([a, b], [along; 2], Convexity::Concave),
        ] {
            assert!(here != other);
        }
    }
}
