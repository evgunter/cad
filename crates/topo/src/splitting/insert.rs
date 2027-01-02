//! Null-edge insertion at an ON vertex: one null edge per **corner of
//! the section** there, hung as the tree those corners make.
//!
//! # The section's corners at a vertex
//!
//! A **cut** is a place in the vertex's sector array where the side
//! changes: cut `c` lies between `entries[c]` and `entries[c + 1]`, inside
//! the corner that they are of, and that sector's face leaves the plane along
//! the cut's **germ**, a direction in the plane. Round the vertex in the
//! plane the solid's material lies between the germs in pairs: each pair
//! is a corner of the section there, and its null edge carries the
//! section's boundary across the vertex from the one germ's face to the
//! other's. The corners pair the cuts as chords of the orbit that do not
//! cross, so they cut the orbit into regions, one per piece of the
//! material round the vertex on one side of the plane, and each region's
//! edges belong at one vertex: the regions are the nodes of a tree whose
//! edges are the corners ([`crate::star::ring_tree`], the boolean pierce
//! ring's reading).
//!
//! Where the runs lie apart, every corner pairs one Above run's two cuts,
//! and the tree is a star: the ON vertex keeps the Below side, and each
//! run's copy takes the run. Where Above runs nest (or Below runs do), a
//! corner pairs cuts of two different runs, and a star would close each
//! section loop across the corners of others.
//!
//! # Reading the corners
//!
//! With one run there is one corner, its two cuts. With more, the
//! corners are read from the order of the germs about the plane's
//! normal ([`section_chords`]), each germ the material starts at paired
//! with the next. The topology decides what it can: a germ beside an
//! entry the plane holds lies along that entry, and the two germs either
//! side of one such entry are ordered with no reading. Only germs of
//! different sectors are ordered by reading their directions, and two
//! that leave along one tangent by reading, one order down, how each
//! face's section curves off it in the plane.
//!
//! # Minting
//!
//! The tree is rooted at the region holding the first Below entry (the
//! **anchor**), which the ON vertex keeps. Each corner hangs, parent
//! first, at the vertex holding its parent region: its copy takes the
//! corner's arc of the orbit, the side away from the anchor, so the copy
//! stands for the child region and is that side's end of the null edge.
//! Each corner's site is its arc's ([`crate::star::arc_site`]),
//! resolved **at execution time** in the current body, which counts the
//! splices of the corners minted before it: a fan, a strut inside the
//! arc's corner where the arc holds no edge, or, where the arc holds every real half-edge of the vertex,
//! the strut whose tip stands for the parent region while the vertex
//! keeps the arc and stands for the child.
//!
//! Orientation is **data** (F9): the end standing for an Above region is
//! the above end ([`Body::mev_null_run`]). Each copy's side verdict is
//! cached ON (the old vertex's own point: structural coincidence).

use geom_core::{Band, Decide, Lever, Real, Sign, Vec3};
use slotmap::SecondaryMap;

use super::neighborhood::Entry;
use super::{NullEdgeRecord, SectionGermFault, SectionGermReading, SplitPlane, SplitReduceError};
use crate::PlaneSide;
use crate::body::Body;
use crate::chord_join::ApexRulingFault;
use crate::entity::{HalfEdgeKey, VertexKey};
use crate::live::Proven;
use crate::null::NewVertexSide;
use crate::sector_face::{ConeApex, SectorCarrier};
use crate::star::{Cut, CutEnd, GermLineFault, GermOrderRead, Leaned, Star, StarFace};

/// **The section's corners at the vertex** (module docs): `cuts` (two or
/// more pairs) paired as the material lies between their germs round
/// the plane's `normal`.
///
/// Cut `c`'s germ lies in the plane inside its sector. Where one bound
/// lies in the plane (its side was On before rules (a) and (b)) the germ
/// is that bound, read off the topology. Where the sector is a cone face
/// at its apex it is `section_germs[c]`, the section's ruling there
/// ([`apex_germ`]). Otherwise it is the star's one germ rule
/// ([`crate::star::germ_line`]): the line of the face's tangent plane and
/// the split plane, signed by the cut's codes, the bound Above
/// ([`crate::star::CutEnd`]), with its lean. The sector sweeps
/// counterclockwise about its face's outward normal from its start to
/// its end, so the material lies counterclockwise of the germ about `n`
/// exactly when the sector's end is Above: there it starts, and it ends
/// at the next germ.
///
/// The two germs either side of one in-plane entry share its direction
/// and are paired with no reading. Their order is the one the
/// alternation of starts and ends fixes from any other germ. Where every
/// germ is one of such a pair, each pair is taken end first: rule (b)'s
/// reflex row sends the entry across only where material lies on both
/// sides of it in the plane. Its safety-default row (a smooth edge,
/// no graze) can reach this too, with no such guarantee.
/// Every other germ, one per such pair, is placed by the star's one
/// order ([`crate::star::germ_order`], counterclockwise about `n`), whose
/// readings are levered as distances by each germ's arm and lean. Two
/// germs of different sectors that the order reads along one direction
/// leave the vertex along one tangent, and are ordered one order down
/// (`curving`): by which way each face's section curves off that tangent
/// in the plane. Two that curve alike there too are a coincidence to the
/// tolerance.
///
/// # Errors
///
/// [`SplitReduceError::SectionGermsEscalated`] where a reading lands in
/// the band; [`SplitReduceError::SectionGermsUnordered`] where a germ has
/// no line, two germs of different sectors lie on one line and curve
/// alike or a face's curvature there does not read, or the order read
/// does not alternate starts and ends.
fn section_chords<T: Decide>(
    body: &Body<T>,
    normal: Vec3<T>,
    hood: &Neighborhood<'_, T>,
    cuts: &[Cut],
    section_germs: &[Option<Vec3<T>>],
    band: Band,
) -> Result<Vec<[usize; 2]>, SplitReduceError> {
    let Neighborhood {
        vertex,
        star,
        entries,
        classes,
        in_plane,
        ..
    } = *hood;
    // Entry `k`'s edge's direction, of one that the plane holds.
    let along = |k: usize| {
        let edge = entries[k].edge();
        let edge = edge.unwrap_or_else(|| unreachable!("an arc between edges lies off the plane"));
        star.bounds[edge].dir.get()
    };
    let n = classes.len();
    let escalated = |reading, diag| SplitReduceError::SectionGermsEscalated {
        vertex,
        reading,
        diag,
    };
    let unordered = |fault| SplitReduceError::SectionGermsUnordered { vertex, fault };
    // Each germ: its direction with its lean, its arm, and the in-plane
    // entry it lies along, if any.
    let germs = cuts
        .iter()
        .map(|&Cut { sector: c, above }| {
            let (a, b) = (c, (c + 1) % n);
            // The germ order reads the corner's lever through the star's
            // seam until it takes the corner's arm.
            let sector = &star.sectors[entries[c].sector()];
            let arm = sector.seam;
            match (in_plane[a], in_plane[b]) {
                (true, false) => return Ok((Leaned::upright(along(a)), arm, Some(a))),
                (false, true) => return Ok((Leaned::upright(along(b)), arm, Some(b))),
                (true, true) => return Err(unordered(SectionGermFault::NoLine)),
                (false, false) => {}
            }
            let StarFace::Tangent(face) = sector.at else {
                let Some(germ) = section_germs[c] else {
                    unreachable!("a cut sector at a cone's apex at {vertex:?} has its germ")
                };
                return Ok((Leaned::upright(germ), arm, None));
            };
            let line = tangent_germ(hood, (c, above), face.vec(), normal, band)?;
            Ok((line, arm, None))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let point = body.resolve_vertex_point(vertex, Proven);
    // How far cut `c`'s face's section curves off the tangent `t`
    // toward `across`, the plane's quarter turn of `t`: poison or
    // unbounded where the surface is singular at the vertex or the
    // plane is tangent to it there, which refuses. At a cone's apex the
    // section is a ruling, straight: it bends by nothing.
    let section_bend = |c: usize, t: Vec3<T>, across: Vec3<T>| -> T {
        let sector = &star.sectors[entries[cuts[c].sector].sector()];
        if let StarFace::Apex(_) = sector.at {
            return T::zero();
        }
        let surface = body.proven_face(sector.face).expect_described();
        geom_brep::implicit_graph_acceleration(surface, point, t, across)
    };
    // Whether germ `b`, tied with germ `a` along `a`'s tangent, curves
    // counterclockwise of it about `normal` (Positive) or clockwise.
    let curving = |a: usize,
                   b: usize,
                   arm: geom_core::Lever<T>|
     -> Result<Sign, SplitReduceError> {
        let t = germs[a].0.dir;
        let across = normal.cross(t);
        let bends = [section_bend(a, t, across), section_bend(b, t, across)];
        match geom_brep::tied_germ_turn(normal, t, bends, arm, band) {
            Ok(sign) => Ok(sign),
            Err(geom_brep::TiedGermsError::Singular) => Err(unordered(SectionGermFault::Singular)),
            Err(geom_brep::TiedGermsError::Lever(escalation)) => {
                Err(escalated(SectionGermReading::Order, escalation.diag()))
            }
        }
    };
    // One germ per group: the two along one in-plane entry share its
    // direction and are ordered by the alternation, not read.
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (i, &(_, _, along)) in germs.iter().enumerate() {
        match groups
            .iter_mut()
            .find(|m| along.is_some() && germs[m[0]].2 == along)
        {
            Some(m) => m.push(i),
            None => groups.push(vec![i]),
        }
    }
    let reps: Vec<_> = groups
        .iter()
        .map(|m| (germs[m[0]].0, germs[m[0]].1))
        .collect();
    let rep = |g: usize| groups[g][0];
    // Counterclockwise about `normal` is clockwise about `−normal`.
    let fault = |why: crate::star::OrderRefusal| match why.decision() {
        GermOrderRead::Side | GermOrderRead::Order
            if why.source().margin.rejected_sign() == Some(Sign::Zero) =>
        {
            unordered(SectionGermFault::Coincident)
        }
        GermOrderRead::Side | GermOrderRead::Order | GermOrderRead::Sense => {
            escalated(SectionGermReading::Order, why.erased())
        }
    };
    let order = crate::star::germ_order(
        &reps,
        -normal,
        crate::star::Ties {
            along: |i: usize, j: usize, line: &crate::star::OneLine| {
                let bends = curving(rep(j), rep(i), reps[i].1.min(reps[j].1));
                let turn = line.ordered_by(bends.map(Some), fault)?;
                Ok(turn == geom_core::NonzeroSign::Positive)
            },
            pair: |i: usize, j: usize, arm| Ok(Some(curving(rep(i), rep(j), arm)?.flip())),
        },
        fault,
        band,
    )?;
    let groups: Vec<&Vec<usize>> = order.iter().map(|&g| &groups[g]).collect();
    // Each pair along one in-plane entry in the order the alternation
    // fixes from the first lone germ, or end first where there is none.
    // The material starts at a germ whose sector ends Above.
    let starts = |i: usize| cuts[i].above == CutEnd::End;
    let first = groups.iter().position(|m| m.len() == 1).unwrap_or(0);
    let mut start = groups[first].len() == 1 && starts(groups[first][0]);
    let mut seq = Vec::with_capacity(cuts.len());
    for k in 0..groups.len() {
        match groups[(first + k) % groups.len()][..] {
            [a] => seq.push(a),
            [a, b] => seq.extend(if starts(a) == start { [a, b] } else { [b, a] }),
            _ => unreachable!("only the two germs beside one entry share a group"),
        }
        start = !starts(
            *seq.last()
                .unwrap_or_else(|| unreachable!("a group has a germ")),
        );
    }
    let m = seq.len();
    if (0..m).any(|j| starts(seq[j]) == starts(seq[(j + 1) % m])) {
        return Err(unordered(SectionGermFault::Alternation));
    }
    Ok((0..m)
        .filter(|&j| starts(seq[j]))
        .map(|j| [cuts[seq[j]].sector, cuts[seq[(j + 1) % m]].sector])
        .collect())
}

/// **A cut's germ, the unit direction the section leaves the vertex in
/// inside its sector**: on a tangent plane the star's one rule
/// ([`crate::star::germ_line`]), and at a cone's apex the section ruling
/// that crosses the way the cut does ([`apex_germ`]).
///
/// # Errors
///
/// [`apex_germ`]'s; [`SplitReduceError::SectionGermsUnordered`] or
/// [`SplitReduceError::SectionGermsEscalated`] where the tangent plane is
/// the split's or is not told from it.
fn section_germ<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    plane: &SplitPlane<T>,
    hood: &Neighborhood<'_, T>,
    &Cut { sector: c, above }: &Cut,
    band: Band,
) -> Result<Vec3<T>, SplitReduceError> {
    match hood.star.sectors[hood.entries[c].sector()].at {
        StarFace::Apex(apex) => apex_germ(body, plane, hood, (c, above, &apex), band),
        StarFace::Tangent(face) => {
            tangent_germ(hood, (c, above), face.vec(), plane.normal.get(), band).map(|g| g.dir)
        }
    }
}

/// Cut `c`'s germ in a tangent-plane sector of outward normal `face`,
/// with its lean ([`crate::star::germ_line`]).
fn tangent_germ<T: Decide>(
    hood: &Neighborhood<'_, T>,
    (c, above): (usize, CutEnd),
    face: Vec3<T>,
    normal: Vec3<T>,
    band: Band,
) -> Result<Leaned<T>, SplitReduceError> {
    let vertex = hood.vertex;
    crate::star::germ_line(
        crate::star::StarCutRead::Line,
        face,
        normal,
        above,
        hood.reaches[hood.entries[c].sector()],
        band,
    )
    .map_err(|fault| match fault {
        GermLineFault::Coplanar => SplitReduceError::SectionGermsUnordered {
            vertex,
            fault: SectionGermFault::NoLine,
        },
        GermLineFault::Undecided(why) => SplitReduceError::SectionGermsEscalated {
            vertex,
            reading: SectionGermReading::Line,
            diag: why.erased(),
        },
    })
}

/// **Cut `c`'s germ where its sector is a cone face at its apex**. The sector's
/// interior is a fan of rulings, not the positive cone of its bounds, so
/// the germ is a ruling of the plane's section: one of its two through the
/// apex, read off the section table over the sector's own face
/// ([`crate::chord_join::wall_section`]), and turned onto the face's
/// nappe. Round the cone the plane is crossed upward at the one and
/// downward at the other, so the cut's side ([`CutEnd`]) says which it is,
/// however far the corner turns
/// ([`crate::chord_join::apex_section_ruling`], the one trace the
/// Boolean's pierce germ reads too).
///
/// # Errors
///
/// [`SplitReduceError::SectionGermsEscalated`] where the table or the
/// reading escalates; [`SplitReduceError::ApexSection`] where the table
/// and the walk disagree on the apex ([`ApexSectionReading`](crate::ApexSectionReading)): the table
/// refuses, or reads the section clear of the apex, or not exactly one of
/// its rulings is crossed the cut's way.
fn apex_germ<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    plane: &SplitPlane<T>,
    hood: &Neighborhood<'_, T>,
    (c, above, apex): (usize, CutEnd, &ConeApex<T>),
    band: Band,
) -> Result<Vec3<T>, SplitReduceError> {
    let Neighborhood { vertex, star, .. } = *hood;
    let k = hood.entries[c].sector();
    let escalated = |diag| SplitReduceError::SectionGermsEscalated {
        vertex,
        reading: SectionGermReading::Line,
        diag,
    };
    let face = star.sectors[k].face;
    let disagrees = |reading| SplitReduceError::ApexSection {
        vertex,
        face,
        reading,
    };
    let arm = star.sectors[k].seam;
    // The side of the plane that the sweep goes to past a ruling: the one the
    // cut's end is on.
    let crossed = |ruling: Vec3<T>| {
        let on = apex.normal_along(ruling).vec().cross(ruling);
        let rises = on.dot(plane.normal.get());
        match above {
            CutEnd::End => rises,
            CutEnd::Start => -rises,
        }
    };
    crate::chord_join::apex_section_ruling(
        body,
        band,
        (plane.origin, plane.normal),
        (face, vertex),
        apex,
        (star.bounds[k].dir.get(), crossed),
        arm,
    )
    .map_err(|fault| match fault {
        ApexRulingFault::Escalated(diag) => escalated(diag),
        ApexRulingFault::Disagrees(reading) => disagrees(reading),
    })
}

/// One ON vertex's classified neighbourhood (`neighborhood::classify`):
/// its star, its entries, each one's side after rules (a) and (b),
/// whether the plane held it before them, and each corner's reach.
#[derive(Clone, Copy)]
pub(super) struct Neighborhood<'a, T: Real> {
    pub vertex: VertexKey,
    pub star: &'a Star<T>,
    pub entries: &'a [Entry],
    pub classes: &'a [PlaneSide],
    pub in_plane: &'a [bool],
    pub reaches: &'a [Lever<T>],
}

/// Mints the vertex's null edges (module docs): one per corner of the
/// section, F9 attributes recorded, each copy cached ON. The rays are
/// read only where two or more runs need their corners ordered.
///
/// # Errors
///
/// [`section_chords`]'s refusals, [`SplitReduceError::SectionGermsUnordered`]
/// where the corners cross as chords of the orbit, and the mint's own.
pub(super) fn insert_null_edges<T: geom_brep::ScalarLanes>(
    body: &mut Body<T>,
    plane: &SplitPlane<T>,
    hood: &Neighborhood<'_, T>,
    sides: &mut SecondaryMap<VertexKey, PlaneSide>,
    records: &mut Vec<NullEdgeRecord>,
    germs: &mut SecondaryMap<HalfEdgeKey, Vec3<T>>,
    band: Band,
) -> Result<(), SplitReduceError> {
    let (vertex, classes) = (hood.vertex, hood.classes);
    let n = classes.len();
    let Some(anchor) = classes.iter().position(|&c| c == PlaneSide::Below) else {
        return Ok(());
    };
    // The cuts: where the sides after rules (a) and (b) change round the
    // star, each sector between an Above bound and a Below one.
    let cuts = crate::star::cuts(n, |k| classes[k] == PlaneSide::Above);
    if cuts.is_empty() {
        return Ok(());
    }
    // Each cut's germ where the join cannot read the section's direction
    // off the face's implicit form: a cone face at its apex, which has no
    // tangent plane there, and a spline wall, which has no implicit form.
    // Read once: it orders the corners at an apex and puts each null-edge
    // half on its arc of the section.
    let mut section_germs = vec![None; n];
    for cut in &cuts {
        let c = cut.sector;
        let sector = &hood.star.sectors[hood.entries[c].sector()];
        if let (StarFace::Tangent(_), false) = (
            sector.at,
            matches!(sector.carrier, SectorCarrier::Spline(_)),
        ) {
            continue;
        }
        let along = |k: usize| {
            hood.entries[k]
                .edge()
                .map(|k| hood.star.bounds[k].dir.get())
        };
        section_germs[c] = match (hood.in_plane[c], hood.in_plane[(c + 1) % n]) {
            (true, false) => along(c),
            (false, true) => along((c + 1) % n),
            (true, true) => None,
            (false, false) => Some(section_germ(body, plane, hood, cut, band)?),
        };
    }
    let members = super::neighborhood::moved(hood.star, hood.entries, classes);
    let corners = match cuts[..] {
        [a, b] => vec![[a.sector, b.sector]],
        _ => section_chords(body, plane.normal.get(), hood, &cuts, &section_germs, band)?,
    };
    let unordered = |fault| SplitReduceError::SectionGermsUnordered { vertex, fault };
    // Each corner as its arc after the anchor, `(p, q)`: the entries
    // `anchor + p + 1 ..= anchor + q`.
    let mut arcs: Vec<(usize, usize)> = corners
        .iter()
        .map(|&[a, b]| {
            let (p, q) = ((a + n - anchor) % n, (b + n - anchor) % n);
            (p.min(q), p.max(q))
        })
        .collect();
    arcs.sort_unstable();
    let mut order = vec![None; n];
    for (i, &(p, q)) in arcs.iter().enumerate() {
        order[p] = Some(2 * i);
        order[q] = Some(2 * i + 1);
    }
    let order: Vec<usize> = order.into_iter().flatten().collect();
    let tree = crate::star::ring_tree(&order, Some(0))
        .ok_or_else(|| unordered(SectionGermFault::Crossing))?;
    // Each strut hangs at the vertex standing for its parent region, and
    // the end its mint leaves on its arc's side stands for its own.
    crate::star::hang(&tree, |strut, parent| {
        let (p, q) = arcs[strut.run];
        let at = parent.unwrap_or(vertex);
        let arc = crate::star::Run {
            start: (anchor + p + 1) % n,
            len: q - p,
        };
        let side = classes[arc.start];
        // A corner pairs a start with an end, and either way round the
        // orbit its arc leaves the one and reaches the other on one side.
        let end = classes[(anchor + q) % n];
        if end != side {
            unreachable!(
                "the corner {:?} at {vertex:?} has an arc from {side:?} to {end:?}",
                (p, q)
            );
        }
        // An arc with no edge hangs its strut inside its corner, before the
        // next edge Q, the first `Edge` entry past the arc (a slit's tip or
        // a cone's apex may hold a second such arc between it and Q). A
        // corner holds at most one arc with no edge that a null edge moves
        // whole: the plane's side changes at most twice inside it (along the plane's one line in a
        // tangent plane; at a cone's apex `c + k cos(φ − φ₀)` has at most two
        // zeros). What lies just outside the arc is in the parent region, and
        // another corner's mint splices only at its own arc's ends, so
        // Q's corner is still at `at`.
        let site = crate::star::arc_site(body, at, &members, arc, || {
            format!("the arc {:?} of {vertex:?}", (p, q))
        });
        let side = match side {
            PlaneSide::Above => NewVertexSide::Above,
            _ => NewVertexSide::Below,
        };
        let mint = body.mev_null_run(site, side)?;
        sides.insert(mint.created.vertex, PlaneSide::On);
        // The halves face the arc's first cut and its last.
        let germs_at = [
            section_germs[(anchor + p) % n],
            section_germs[(anchor + q) % n],
        ];
        for (half, germ) in mint.halves.into_iter().zip(germs_at) {
            if let Some(germ) = germ {
                germs.insert(half, germ);
            }
        }
        records.push(NullEdgeRecord {
            at_vertex: mint.at,
            edge: mint.created.edge,
            attr: mint.attr,
            dangling: site.dangling(),
        });
        Ok::<_, SplitReduceError>(mint.run_end)
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use crate::live::Proven;

    /// **A cut between two arcs of one corner is read at the face's reach.** The
    /// top of a slab some 20 across has a square corner between two sides 0.1 long, and
    /// the plane, tilted by 3 of the band's zeros a metre, goes across the top between
    /// them. Both sides are in the plane to the band and stand off its line, so one of
    /// the corner's cuts lies between arcs with no edge beside it, and leaves along the
    /// line. Red where the line is levered at the sides' own length, which reads
    /// the top along the plane.
    #[test]
    fn a_cut_between_two_arcs_is_read_at_the_faces_reach() {
        use crate::test_support_fixtures::{prism, split_plane};
        use geom_core::{Band, Point3, Tol, Vec3};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let profile = [(0.0, 0.0), (0.1, 0.0), (20.0, 1.0), (1.0, 20.0), (0.0, 0.1)];
        let built = prism::<f64>(&profile, 1.0, tol);
        let tilt = 3.0 * band.zero();
        let plane = split_plane(
            Point3::new(0.0, 0.0, 1.0),
            Vec3::new(tilt, -tilt, 1.0).normalize(),
            tol,
        );
        let vertex = built.top[0];
        let operand = crate::test_support::finished("the slab", built.body.clone(), tol);
        let (sides, _) = crate::vertex_sides(&operand, &plane, tol).unwrap();
        let tips = crate::sector_shape::SlitTips::of(&built.body);
        let hood = crate::splitting::neighborhood::classify(
            &built.body,
            &plane,
            &sides,
            vertex,
            &tips,
            band,
        )
        .unwrap();
        let classes = &hood.classes;
        let hood = super::Neighborhood {
            vertex,
            star: &hood.star,
            entries: &hood.entries,
            classes,
            in_plane: &hood.in_plane,
            reaches: &hood.reaches,
        };
        let cuts = crate::star::cuts(classes.len(), |k| classes[k] == crate::PlaneSide::Above);
        let n = classes.len();
        let mut between = cuts.iter().filter(|cut| {
            ![cut.sector, (cut.sector + 1) % n].map(|k| hood.in_plane[k])[..].contains(&true)
        });
        let cut = between.next().expect("a cut between two arcs");
        assert!(
            between.next().is_none(),
            "one cut between two arcs: {cuts:?}"
        );
        let germ = super::section_germ(&built.body, &plane, &hood, cut, band);
        let germ = germ.unwrap_or_else(|e| panic!("{cut:?}: {e:?}"));
        let line = Vec3::new(1.0, 1.0, 0.0).normalize();
        assert!(
            germ.dot(line) > 0.999,
            "across the top along the line: {germ:?}"
        );
    }

    /// **A reflex corner whose two Below edges bound different pieces
    /// hangs its corners as a path.** A plane through the L-prism's
    /// reflex corner, leaning across it, leaves Above the arc that the reflex
    /// sector passes between its edges and the vertical edge, one piece, and Below the two top
    /// edges, each bounding a piece of its own. At each of the corner's
    /// three orbit starts the reduction builds, and the three edges leave
    /// three vertices: the vertical edge's is the above end of both null
    /// edges, each top edge's the below end of one. A null edge per Above
    /// run would keep both top edges at the corner.
    #[test]
    fn a_reflex_corner_whose_below_edges_bound_two_pieces_hangs_a_path() {
        use crate::test_support_fixtures::{prism, split_plane};
        use geom_core::{Point3, Tol, Vec3};
        let tol = Tol::witness();
        let profile = [
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 1.0),
            (1.0, 1.0),
            (1.0, 2.0),
            (0.0, 2.0),
        ];
        let (theta, phi) = (std::f64::consts::TAU * 0.37 / 12.0, 0.05_f64);
        let plane = split_plane(
            Point3::new(1.0, 1.0, 1.0),
            -Vec3::new(theta.cos() * phi.cos(), theta.sin() * phi.cos(), phi.sin()),
            tol,
        );
        let built = prism::<f64>(&profile, 1.0, tol);
        let corner = built.top[3];
        let starts = built.body.vertex_orbit_linked(corner);
        assert_eq!(starts.len(), 3, "the reflex corner has three edges");
        for start in starts.iter().copied() {
            let mut body = built.body.clone();
            body.get_vertex_mut(corner).unwrap().emanating = Some(start);
            let red = crate::splitting::reduce(&body, &plane, tol).unwrap();
            // The vertex each of the corner's edges leaves now, keyed by
            // its far end: +x, +y, −z.
            let at = |far: (f64, f64, f64)| {
                let he = starts
                    .iter()
                    .copied()
                    .find(|&he| {
                        let p = red
                            .body
                            .resolve_vertex_point(red.body.proven_half_edge_end(he), Proven);
                        (p.x, p.y, p.z) == far
                    })
                    .unwrap();
                red.body.get_half_edge(he).unwrap().start
            };
            let (x, y, z) = (
                at((2.0, 1.0, 1.0)),
                at((1.0, 2.0, 1.0)),
                at((1.0, 1.0, 0.0)),
            );
            let ours: Vec<_> = red
                .null_edges
                .iter()
                .filter(|r| [x, y, z].contains(&r.attr.above_end))
                .map(|r| (r.attr.above_end, r.attr.below_end, r.dangling))
                .collect();
            let mut belows = [ours[0].1, ours[1].1];
            belows.sort_unstable();
            let mut want = [x, y];
            want.sort_unstable();
            assert!(
                x != y
                    && ours.len() == 2
                    && ours.iter().all(|&(a, _, dangling)| a == z && !dangling)
                    && belows == want,
                "start {start:?}: +x at {x:?}, +y at {y:?}, −z at {z:?}; null edges (above, \
                 below, dangling) {ours:?}"
            );
        }
    }
}
