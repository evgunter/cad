//! **Which neighbours a merge makes one** (DESIGN `[topology.conventions]`,
//! `[verdicts.consumers]`'s simplification).
//!
//! A [`Link`] joins the two faces either side of an edge unless they are
//! decided to be two. A run ([`NeighbourRuns`]) is every face the links and
//! the glued classes reach from one, followed on the faces as they stand
//! before anything merges, and not read again on the record it is left on.
//! It merges **whole or not at all**:
//!
//! - [`run_is_one`] is the one place that says whether it may. A run it does
//!   not admit is left ([`Stands::Left`]), with why.
//! - Neighbours that wear one record are no question for it: they merge
//!   first, since that moves nothing, and so do the faces a Boolean's glue
//!   decided one. So a left run still merges its faces that wear one record
//!   on one side, the record the glue leaves them on included.
//! - A run that is admitted and whose merge meets a refusal further on is
//!   left the same way ([`NeighbourRuns::leave`]).

use std::collections::{BTreeMap, BTreeSet};

use geom_core::Band;

use crate::body::Body;
use crate::entity::FaceKey;
use crate::merge_faces::MergeCoplanarError;
use crate::one_record::{ClassReading, ClassUnheld, OneRecord, Wearer};

/// **Two faces either side of an edge that are not decided to be two.**
#[derive(Clone, Copy, Debug)]
pub(crate) struct Link {
    /// The faces, `he_plus`'s first.
    pub(crate) faces: [FaceKey; 2],
    /// Whether they are one already: on one side of one record, or two
    /// faces of one glued class facing alike.
    pub(crate) one: bool,
}

/// What becomes of a run.
#[derive(Clone, Debug)]
enum Stands {
    /// Its faces are one already across every link of it.
    One,
    /// It merges whole, on the record its token keeps.
    Whole(Option<OneRecord>),
    /// It is left as it is, for this reason.
    Left(MergeCoplanarError),
}

/// One run: its faces, its links and the glued classes with a face in it.
#[derive(Clone, Debug)]
struct Run {
    /// Its faces that a link names, in face-arena order.
    faces: Vec<FaceKey>,
    /// Its links, in edge-arena order.
    links: Vec<Link>,
    /// Its glued classes, by place in the act's list.
    classes: Vec<usize>,
    stands: Stands,
}

/// **The runs of one merge**, read once on the body as handed in.
#[derive(Clone, Debug)]
pub(crate) struct NeighbourRuns<'g> {
    glued: &'g [Vec<Wearer>],
    runs: Vec<Run>,
    /// The run of each linked face.
    run_of: BTreeMap<FaceKey, usize>,
}

/// **What a merge does with its runs as they stand**
/// ([`NeighbourRuns::plan`]).
#[derive(Clone, Debug, Default)]
pub(crate) struct Plan {
    /// Each face the merge joins to a neighbour, with those neighbours, in
    /// edge-arena order.
    pub(crate) across: BTreeMap<FaceKey, Vec<FaceKey>>,
    /// The acts, by unit: what leaves the faces of one unit on one record.
    pub(crate) acts: BTreeMap<usize, Vec<OneRecord>>,
    /// The unit of each face in [`Self::across`]: the faces that acts and
    /// links bind together.
    pub(crate) unit_of: BTreeMap<FaceKey, usize>,
}

/// **May this run be one face**: the one predicate over a run.
///
/// Where one record the run wears holds every cell the merge would move
/// ([`Body::class_token`]), and every record of it is shown to face as the
/// kept one does ([`crate::one_record::not_shown_facing`]), its token; the
/// glued classes with a face in the run are read with it. Every face counts
/// as changed by the operation.
///
/// **A run left because nothing read it is an undecided reading on the
/// record** ([`crate::pcurves::unread`]). An undecided link or cell is one
/// already. So a box in which the run might merge does not certify as a box
/// in which it stays (ERROR-DESIGN E6).
///
/// # Errors
///
/// Why the run stays.
pub(crate) fn run_is_one<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    faces: &[FaceKey],
    classes: &[&[Wearer]],
    band: Band,
) -> Result<Option<OneRecord>, MergeCoplanarError> {
    let token = body.class_token(faces, classes, band).map_err(|refusal| {
        if matches!(refusal.reading, ClassReading::Unread(_)) {
            let _ = crate::pcurves::unread::<T>(band);
        }
        MergeCoplanarError::ClassUnheld { refusal }
    })?;
    let Some(token) = token else {
        return Ok(None);
    };
    let class = body.class_of(faces, classes);
    match crate::one_record::not_shown_facing(body, &class, token.kept(), band) {
        Some(faces) => Err(MergeCoplanarError::RunFacing { faces }),
        None => Ok(Some(token)),
    }
}

/// Disjoint sets over `0..n`.
struct Sets(Vec<usize>);

impl Sets {
    fn of(n: usize) -> Self {
        Self((0..n).collect())
    }

    /// The root of `i`'s set, each link it walks halved.
    fn root(&mut self, mut i: usize) -> usize {
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.root(a), self.root(b));
        self.0[a] = b;
    }
}

impl<'g> NeighbourRuns<'g> {
    /// **The runs `links` and `glued` make of `body`'s faces, each read
    /// whole**: a run with a link between two faces that are not one
    /// already is asked ([`run_is_one`]).
    pub(crate) fn read<T: crate::props::AtRestPolicy>(
        body: &Body<T>,
        links: &[Link],
        glued: &'g [Vec<Wearer>],
        band: Band,
    ) -> Self {
        let linked: BTreeSet<FaceKey> = links.iter().flat_map(|l| l.faces).collect();
        let faces: Vec<FaceKey> = body
            .faces()
            .map(|(f, _)| f)
            .filter(|f| linked.contains(f))
            .collect();
        let at: BTreeMap<FaceKey, usize> = faces.iter().enumerate().map(|(i, &f)| (f, i)).collect();
        let mut sets = Sets::of(faces.len() + glued.len());
        for l in links {
            sets.join(at[&l.faces[0]], at[&l.faces[1]]);
        }
        for (c, class) in glued.iter().enumerate() {
            for f in class.iter().flat_map(|w| &w.moves) {
                if let Some(&i) = at.get(f) {
                    sets.join(faces.len() + c, i);
                }
            }
        }
        // The runs in the order of their first face, then the classes no
        // linked face is in.
        let mut ids: BTreeMap<usize, usize> = BTreeMap::new();
        let mut runs: Vec<Run> = Vec::new();
        let mut run_of = BTreeMap::new();
        let mut id = |sets: &mut Sets, runs: &mut Vec<Run>, i: usize| {
            *ids.entry(sets.root(i)).or_insert_with(|| {
                runs.push(Run {
                    faces: Vec::new(),
                    links: Vec::new(),
                    classes: Vec::new(),
                    stands: Stands::One,
                });
                runs.len() - 1
            })
        };
        for (i, &f) in faces.iter().enumerate() {
            let run = id(&mut sets, &mut runs, i);
            runs[run].faces.push(f);
            run_of.insert(f, run);
        }
        for c in 0..glued.len() {
            let run = id(&mut sets, &mut runs, faces.len() + c);
            runs[run].classes.push(c);
        }
        for &l in links {
            runs[run_of[&l.faces[0]]].links.push(l);
        }
        for run in &mut runs {
            if run.links.iter().all(|l| l.one) {
                continue;
            }
            let classes: Vec<&[Wearer]> =
                run.classes.iter().map(|&c| glued[c].as_slice()).collect();
            run.stands = match run_is_one(body, &run.faces, &classes, band) {
                Ok(token) => Stands::Whole(token),
                Err(why) => Stands::Left(why),
            };
        }
        Self {
            glued,
            runs,
            run_of,
        }
    }

    /// The run of `face` that merges whole across a link of two faces that
    /// were not one: the one a refusal of its merge leaves standing. None
    /// for every other face.
    pub(crate) fn whole_at(&self, face: FaceKey) -> Option<usize> {
        let &run = self.run_of.get(&face)?;
        matches!(self.runs[run].stands, Stands::Whole(_)).then_some(run)
    }

    /// Leaves run `run` as it is: `why` is what its merge refused on.
    pub(crate) fn leave(&mut self, run: usize, why: MergeCoplanarError) {
        self.runs[run].stands = Stands::Left(why);
    }

    /// The runs left as they are, each with its faces and why.
    pub(crate) fn left(&self) -> impl Iterator<Item = (&[FaceKey], &MergeCoplanarError)> {
        self.runs.iter().filter_map(|run| match &run.stands {
            Stands::Left(why) => Some((run.faces.as_slice(), why)),
            Stands::One | Stands::Whole(_) => None,
        })
    }

    /// **What the merge does with the runs as they stand.** A run that
    /// merges whole joins its every link and acts on its one token. Any
    /// other joins the faces that are one already: each glued class is read
    /// with the links of that kind its faces lie on, and acts; then two
    /// neighbours the acts leave on one side of one record are one too.
    ///
    /// # Errors
    ///
    /// The refusal of a glued class that no record holds.
    pub(crate) fn plan<T: crate::props::AtRestPolicy>(
        &self,
        body: &Body<T>,
        band: Band,
    ) -> Result<Plan, ClassUnheld> {
        let mut plan = Plan::default();
        let mut units = 0;
        let join = |plan: &mut Plan, [a, b]: [FaceKey; 2]| {
            plan.across.entry(a).or_default().push(b);
            plan.across.entry(b).or_default().push(a);
        };
        for run in &self.runs {
            if let Stands::Whole(token) = &run.stands {
                run.links.iter().for_each(|l| join(&mut plan, l.faces));
                plan.unit_of.extend(run.faces.iter().map(|&f| (f, units)));
                plan.acts.insert(units, token.iter().cloned().collect());
                units += 1;
                continue;
            }
            // The run's faces and classes, bound by what is one already.
            let at: BTreeMap<FaceKey, usize> =
                run.faces.iter().enumerate().map(|(i, &f)| (f, i)).collect();
            let n = run.faces.len();
            let mut sets = Sets::of(n + run.classes.len());
            let one: BTreeSet<FaceKey> = run
                .links
                .iter()
                .filter(|l| l.one)
                .flat_map(|l| l.faces)
                .collect();
            for l in run.links.iter().filter(|l| l.one) {
                sets.join(at[&l.faces[0]], at[&l.faces[1]]);
            }
            for (k, &c) in run.classes.iter().enumerate() {
                for f in self.glued[c].iter().flat_map(|w| &w.moves) {
                    if let Some(&i) = at.get(f) {
                        sets.join(n + k, i);
                    }
                }
            }
            // Each set read whole, once.
            let mut tokens: BTreeMap<usize, OneRecord> = BTreeMap::new();
            let roots: Vec<usize> = (0..n + run.classes.len()).map(|i| sets.root(i)).collect();
            for &r in &roots.iter().copied().collect::<BTreeSet<usize>>() {
                let faces: Vec<FaceKey> = (0..n)
                    .filter(|&i| roots[i] == r && one.contains(&run.faces[i]))
                    .map(|i| run.faces[i])
                    .collect();
                let classes: Vec<&[Wearer]> = run
                    .classes
                    .iter()
                    .enumerate()
                    .filter(|&(k, _)| roots[n + k] == r)
                    .map(|(_, &c)| self.glued[c].as_slice())
                    .collect();
                if let Some(token) = body.class_token(&faces, &classes, band)? {
                    tokens.insert(r, token);
                }
            }
            let after = |f: FaceKey| {
                let record = body.proven_face(f).record();
                let worn = (record.surface, record.sense);
                tokens
                    .get(&roots[at[&f]])
                    .map_or(worn, |t| t.after(f, worn))
            };
            let mut joined: BTreeSet<FaceKey> = BTreeSet::new();
            for l in &run.links {
                let [a, b] = l.faces;
                if l.one || after(a) == after(b) {
                    join(&mut plan, l.faces);
                    joined.extend(l.faces);
                    sets.join(at[&a], at[&b]);
                }
            }
            // The units: a set's faces and its acts, which a link the acts
            // made may bind to another set's.
            let mut ids: BTreeMap<usize, usize> = BTreeMap::new();
            let mut unit = |sets: &mut Sets, i: usize| {
                *ids.entry(sets.root(i)).or_insert_with(|| {
                    units += 1;
                    units - 1
                })
            };
            for (i, &f) in run.faces.iter().enumerate() {
                if joined.contains(&f) {
                    plan.unit_of.insert(f, unit(&mut sets, i));
                }
            }
            for (r, token) in tokens {
                plan.acts.entry(unit(&mut sets, r)).or_default().push(token);
            }
        }
        Ok(plan)
    }
}
