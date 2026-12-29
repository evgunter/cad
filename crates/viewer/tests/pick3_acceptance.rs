//! The band-ordered door over the corpus, through the REAL door.
//!
//! Two claims are pinned here, in ONE pass over every landing of the
//! parametric corpus and the gallery ring:
//!
//! - **`Pruned == Every`.** `PickIndex::pick` — `pick_face` over the
//!   picture's parts — answers what an EXHAUSTIVE walk of every
//!   candidate box the ray meets answers: the one hit, the miss, or the
//!   whole LIST of a refusal, face for face, at the same parameter and
//!   point. The exhaustive walk calls `ray_triangle_from` and `answer_of`,
//!   the door's own leaves, so it restates neither the crossing nor the
//!   band order: what it does not have is the box cull, which is
//!   exactly what is under test. A culled candidate is a face the front
//!   would have listed, or a face it would have answered instead.
//! - **The door loses no aimed vertex** that the least-`t` crossing of
//!   the same candidates names: the front always holds the least
//!   crossing.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use std::collections::{BTreeMap, BTreeSet};

use editor_core::{Evaluation, RecipeNodeId, UnnamedEntity};
use viewer::pickindex::PickIndex;

use crate::common::corpus_pick::{
    FlatHit, FlatReference, over_every_landing, tie_rays_for, wide_aim,
};
use editor_core::test_support::listed;

// ---------------------------------------------------------------
// The exhaustive walk is `common::corpus_pick`'s `FlatReference`: every
// candidate box the ray meets, through `ray_triangle_from` and the door's
// own `answer_of`. No cull, no order of its own.
// ---------------------------------------------------------------

/// The least-`t` crossing, then position: the oracle the wide aim's
/// `aim_lost` column is measured against — the crossing the front
/// must hold.
fn by_least_t(seen: &[FlatHit]) -> Option<FlatHit> {
    seen.iter().copied().reduce(|b, c| {
        if c.t < b.t || (c.t == b.t && (c.part, c.item) < (b.part, b.item)) {
            c
        } else {
            b
        }
    })
}

// ---------------------------------------------------------------
// The two aims.
// ---------------------------------------------------------------

/// The tie-break aim: what the early-out column is measured over.
#[derive(Default, Debug)]
struct TieTable {
    rays: usize,
    /// The door's answer differs from the exhaustive walk's — the
    /// hit, the miss, or the refusal's whole list. The box cull is the
    /// only difference between them, so any count here is the cull
    /// skipping a candidate the band rule keeps.
    pruned_differs: usize,
    /// The door refused: the front named more than one face. The
    /// tie-break aim points at shared edges and vertices by
    /// construction, so this is most of it.
    ///
    /// **A LIVENESS guard, and nothing more.** It is asserted non-zero
    /// so that a corpus which stopped producing refusals cannot leave
    /// the rows below passing over an aim that never reached one; it
    /// measures nothing about the refusal itself. What does is the
    /// per-ray `Pruned == Every` above — which compares the whole LIST
    /// — and the wide aim's `aim_lost`, which asks by identity whether
    /// the face a ray was aimed at is among the ones the door names.
    refused: usize,
    /// The aimed point is not answered: the winner is beyond it, or
    /// the ray misses. Printed, not pinned — the corpus's shape, and
    /// the row above it is
    /// `work/edit/pick-closed-acceptance-loses-a-graze-to-rounding`.
    beyond_or_miss: usize,
    examples: Vec<String>,
}

/// The wide aim against the least-`t` crossing of the same candidates.
#[derive(Default, Debug)]
struct WideTable {
    rays: usize,
    /// The door refused on this ray: the wide aim's own count of the
    /// class the ruling opened. Printed, not pinned — it is the
    /// corpus's shape.
    refused: usize,
    /// Of those refusals, the ones a hit at the AIMED PARAMETER is in
    /// — the reading the `aim_lost` column used to take for "the aim
    /// was kept".
    refused_at_the_aim: usize,
    /// And of THOSE, the ones that name the aimed vertex's own face:
    /// what survives the identity reading. The gap between the two is
    /// what the looser rule was counting.
    refused_naming_the_aim: usize,
    /// How many faces each refusal named, counted by arity. Incidence
    /// at a box corner is three, so four and six are the arities that
    /// say something else is going on — coincident faces of two
    /// instances, or a ray through two vertices of one body — and
    /// `wide_arity_examples` names the first of each.
    tied_arity: BTreeMap<usize, usize>,
    /// The first refusal of each arity above three, with the vertex it
    /// was aimed through and every face it named.
    wide_arity_examples: BTreeMap<usize, String>,
    moved: usize,
    moved_farther: usize,
    aimed_least: usize,
    aimed_door: usize,
    aim_lost: usize,
    aim_gained: usize,
    aim_lost_examples: Vec<String>,
}

/// `Pruned == Every` over the tie-break aim, and the aim's own shape.
fn tie_sweep(
    name: &str,
    step: &str,
    index: &PickIndex,
    eval: &Evaluation<f64>,
    table: &mut TieTable,
) {
    let reference = FlatReference::of(index, eval.tolerance());
    let names = patch_names(index, eval);
    for (ray, reach) in tie_rays_for(index) {
        table.rays += 1;
        let (exhaustive, _) = reference.pick(&ray);
        let door = listed(index.pick(eval, &ray));
        if door.len() > 1 {
            table.refused += 1;
        }
        // `Pruned == Every` over hit AND refusal: the two lists agree
        // face for face, in order, at the same parameter and point.
        let same = door.len() == exhaustive.len()
            && door.iter().zip(&exhaustive).all(|(d, e)| {
                let part = &index.parts()[e.part];
                names[e.part][e.patch]
                    .as_ref()
                    .is_ok_and(|name| *name == d.name)
                    && (part.node(), part.body()) == (d.node, d.body)
                    && d.t.to_bits() == e.t.to_bits()
                    && d.point.same_bits(e.point)
            });
        if !same {
            table.pruned_differs += 1;
            if table.examples.len() < 8 {
                table.examples.push(format!(
                    "{name}/{step}: PRUNED DIFFERS {:?} reach {reach}: door {:?} exhaustive {:?}",
                    ray.dir,
                    door.iter().map(|d| d.t).collect::<Vec<_>>(),
                    exhaustive.iter().map(|e| e.t).collect::<Vec<_>>()
                ));
            }
        }
        // The NEAREST of the list, not its first entry: the list's
        // order is the door's target order and decides nothing, so
        // "did the walk reach the aimed point" is a question about the
        // smallest parameter the answer holds.
        let nearest = exhaustive
            .iter()
            .min_by(|left, right| left.t.total_cmp(&right.t));
        match nearest {
            None => table.beyond_or_miss += 1,
            Some(win) if win.t > reach + 1e-9 => table.beyond_or_miss += 1,
            Some(_) => {}
        }
    }
}

/// Each part's patch names, in the index's part order.
fn patch_names(
    index: &PickIndex,
    eval: &Evaluation<f64>,
) -> Vec<Vec<Result<pncad::prelude::StableName, UnnamedEntity>>> {
    index
        .parts()
        .iter()
        .map(|part| {
            part.patch_names(eval)
                .expect("the parts are of this evaluation")
        })
        .collect()
}

/// The wide aim: the door against the least-`t` crossing of the same
/// candidates.
fn wide_sweep(
    name: &str,
    step: &str,
    index: &PickIndex,
    eval: &Evaluation<f64>,
    table: &mut WideTable,
) {
    let reference = FlatReference::of(index, eval.tolerance());
    // Each part's patch names, and which patches each of its positions
    // belongs to: the aim knows WHICH FACE it aimed at, and a hit on
    // another face at the same depth is not that aim kept.
    let names = patch_names(index, eval);
    let faces_at: Vec<BTreeMap<u32, BTreeSet<usize>>> = index
        .parts()
        .iter()
        .map(|part| {
            let mut faces_at: BTreeMap<u32, BTreeSet<usize>> = BTreeMap::new();
            for (patch, p) in part.mesh().patches.iter().enumerate() {
                for tri in &p.triangles {
                    for &corner in tri {
                        faces_at.entry(corner).or_default().insert(patch);
                    }
                }
            }
            faces_at
        })
        .collect();
    for aim in wide_aim(index) {
        let (pi, part, v, dir, reach) = (
            aim.part,
            &index.parts()[aim.part],
            aim.at,
            aim.dir,
            aim.reach,
        );
        // The faces this vertex is a corner of, as the keys a hit
        // carries.
        let aimed_faces: Vec<(RecipeNodeId, u32, &pncad::prelude::StableName)> = faces_at[pi]
            .get(&(aim.vertex as u32))
            .into_iter()
            .flatten()
            .filter_map(|&patch| names[pi][patch].as_ref().ok())
            .map(|name| (part.node(), part.body(), name))
            .collect();
        let is_aimed = |node: RecipeNodeId, body: u32, name: &pncad::prelude::StableName| {
            aimed_faces
                .iter()
                .any(|(n, b, aimed)| *n == node && *b == body && *aimed == name)
        };
        let ray = aim.ray();
        table.rays += 1;
        let least = by_least_t(&reference.every(&ray));
        let here = listed(index.pick(eval, &ray));
        // The aim is ANSWERED FOR when the door names the
        // aimed vertex's OWN face at the aimed parameter —
        // one of the faces it names when it answers, any of
        // them when it refuses, because a refusal that
        // lists the aimed face has not lost it. By identity
        // and not by depth alone: a different face at the
        // same parameter is a different answer.
        let at_reach = |t: f64| (t - reach).abs() < 1e-9;
        let aimed_least = least.is_some_and(|s| {
            at_reach(s.t)
                && names[s.part][s.patch].as_ref().is_ok_and(|name| {
                    is_aimed(
                        index.parts()[s.part].node(),
                        index.parts()[s.part].body(),
                        name,
                    )
                })
        });
        let aimed_here = here
            .iter()
            .any(|h| at_reach(h.t) && is_aimed(h.node, h.body, &h.name));
        if here.len() > 1 {
            table.refused += 1;
            *table.tied_arity.entry(here.len()).or_default() += 1;
            if here.len() > 3 {
                table
                    .wide_arity_examples
                    .entry(here.len())
                    .or_insert_with(|| {
                        format!(
                            "{name}/{step}: {} faces {dir:?} through {v:?} reach \
                             {reach}: {}",
                            here.len(),
                            here.iter()
                                .map(|h| format!(
                                    "[node {:?} body {} {} {:?} t {}]",
                                    h.node, h.body, h.name, h.name.path, h.t
                                ))
                                .collect::<Vec<_>>()
                                .join(" | ")
                        )
                    });
            }
            // What the identity rule costs, counted rather
            // than argued: refusals the DEPTH rule alone
            // would have called the aim kept, and how many
            // of them the identity rule still does.
            if here.iter().any(|h| at_reach(h.t)) {
                table.refused_at_the_aim += 1;
                table.refused_naming_the_aim += usize::from(aimed_here);
            }
        }
        table.aimed_least += usize::from(aimed_least);
        table.aimed_door += usize::from(aimed_here);
        table.aim_gained += usize::from(aimed_here && !aimed_least);
        if aimed_least && !aimed_here {
            table.aim_lost += 1;
            if table.aim_lost_examples.len() < 8 {
                table.aim_lost_examples.push(format!(
                    "{name}/{step}: AIM LOST {dir:?} through {v:?} reach {reach}: \
                     least {:?} door {:?}",
                    least.map(|s| s.t),
                    here.iter().map(|h| h.t).collect::<Vec<_>>()
                ));
            }
        }
        // "Moved" reads the NEAREST of what the door names,
        // not the first entry of a list whose order decides
        // nothing.
        let front = here.iter().min_by(|left, right| left.t.total_cmp(&right.t));
        if let (Some(m), Some(h)) = (least, front)
            && m.t.to_bits() != h.t.to_bits()
        {
            table.moved += 1;
            if h.t > m.t {
                table.moved_farther += 1;
            }
        }
    }
}

/// **The door answers what an exhaustive walk answers, and loses no
/// aimed vertex.**
///
/// One pass over every landing, both aims.
///
/// `pruned_differs` is the property the box cull's argument claims:
/// `PickIndex::pick` runs `pick_face`, whose walk skips a candidate
/// whose box is entered beyond the least crossing's reach, and the
/// exhaustive walk here runs the same leaves over EVERY candidate box
/// the ray meets. The two answers agree on every ray or the cull is
/// wrong.
///
/// `aim_lost` counts aims whose least crossing is the aimed vertex's
/// OWN face at the aimed parameter and which the door does not name —
/// the refusal that LISTS that face has not lost it, and a different
/// face at the same depth is not it. The front always holds the least
/// crossing, so a count here is the door dropping it.
///
/// `refused` is a LIVENESS guard on the tie-break aim, not a
/// measurement of the refusal: the aim points at shared edges and
/// vertices by construction, so a zero there would mean the corpus
/// stopped producing the case and the claims above were passing over
/// nothing.
///
/// The counts are printed. The asserted ones are named below; the
/// rest are the corpus's shape.
#[test]
fn the_door_answers_the_exhaustive_walk_and_keeps_every_aimed_vertex() {
    let mut tie = TieTable::default();
    let mut wide = WideTable::default();
    over_every_landing(|name, step, index, eval| {
        tie_sweep(name, step, index, eval, &mut tie);
        wide_sweep(name, step, index, eval, &mut wide);
    });
    println!("# EDIT-PICK3 tie-break aim: {tie:#?}");
    println!("# EDIT-PICK3 wide aim: {wide:#?}");
    assert!(
        tie.rays > 18_000,
        "the tie-break aim is the whole corpus's, not a subset: {} rays",
        tie.rays
    );
    assert!(
        wide.rays > 390_000,
        "the wide aim is the whole corpus's: {} rays",
        wide.rays
    );
    assert_eq!(
        tie.pruned_differs, 0,
        "the door's answer differs from the exhaustive walk's on {} of {} rays — the box cull \
         is skipping a candidate the band rule keeps, which costs a hit its answer or a \
         refusal an entry",
        tie.pruned_differs, tie.rays
    );
    assert!(
        tie.refused > 0,
        "the tie-break aim reached no refusal at all, so `Pruned == Every` over a refusal's \
         list ran over no refusal: the corpus, not the door, is what this says moved: {tie:#?}"
    );
    assert_eq!(
        wide.aim_lost, 0,
        "the door names none of {} aimed vertices the least crossing answered",
        wide.aim_lost
    );
}
