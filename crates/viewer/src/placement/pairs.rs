//! **The mates a draft's rows write together**: a loaded mate's pairs made
//! one again, a new row joined to the mate it repeats an equation of, and
//! which way round a row given no sense is read.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use super::*;
use crate::one_mate::{ApartOf, Joined, SaysSecond, facing, joined, joined_as_written};
use editor_core::mate::Gap;
use pncad::document::pose::{PoseDef, PoseValue};
use pncad::geom_core::RigidMotion;
use pncad::geom_core::linalg::{Point3, Vec3};

/// What a draft's rows write.
#[derive(Default)]
pub(super) struct Written {
    pub(super) mates: Vec<ProposedMate>,
    /// [`PlacementProposal::opens`].
    pub(super) opens: Vec<(usize, bool)>,
    /// [`PlacementProposal::offsets_gone`].
    pub(super) offsets_gone: Vec<Formula>,
}

/// **The mates `draft`'s `live` rows write.** The pairs of a mate that says
/// several are made one again ([`Writer::loaded_mate`]), and a row that
/// repeats an equation of a mate before it makes that mate finer, where the
/// kernel has one mate for the two ([`Writer::new_row`]). A row that joins
/// none is a mate of its own, and the door says why it may not be.
pub(super) fn written(
    draft: &mut DraftInputs,
    read: Landed<'_>,
    live: &[usize],
) -> Result<Written, PlacementError> {
    let mut writer = Writer {
        draft,
        read,
        out: Written::default(),
    };
    let mut rest = live;
    while let Some(&first) = rest.first() {
        let rows = &writer.draft.rows;
        let pairs = (rest.iter())
            .take_while(|&&at| at == first || rows[at].pairs_with(&rows[first]))
            .count();
        let (pairs, later) = rest.split_at(pairs);
        rest = later;
        if rows[first].pair.is_some() {
            writer.loaded_mate(pairs)?;
        } else {
            writer.new_row(first)?;
        }
    }
    Ok(writer.out)
}

/// The landed pair a draft is read against, and its tolerance.
pub(super) type Landed<'a> = (&'a Doc<ProfileProgram>, &'a Evaluation<f64>, Tol);

/// Whether `rows` are the whole of one mate seated as the bundle holds it:
/// what they are stood off by aside, so a chart on it is the bundle's.
pub(super) fn whole_as_loaded(rows: &[&MateRow]) -> bool {
    rows.iter().all(|row| {
        row.as_loaded() && (row.pair.as_ref()).is_none_or(|pair| pair.count == rows.len())
    })
}

/// [`written`], under way.
struct Writer<'d, 'a> {
    draft: &'d mut DraftInputs,
    read: Landed<'a>,
    out: Written,
}

impl Writer<'_, '_> {
    /// Row `at`'s mate.
    fn mate(&self, at: usize) -> Result<ProposedMate, PlacementError> {
        self.draft.row_mate(self.read, at)
    }

    /// `mate`, read ([`Asked::read`]).
    fn asked(&self, mate: Mate<Formula>) -> Option<Asked> {
        self.draft.asked(self.read, mate)
    }

    /// Where the copy stands now.
    fn stands(&self) -> Option<RigidMotion<f64>> {
        let (doc, ev, _) = self.read;
        pncad::document::SolvedPoses::of(doc, ev).relative(self.draft.door.placement)
    }

    /// Row `at` read with its `to` not turned, where its sense is no one's
    /// choice yet.
    fn unturned(&self, at: usize) -> Option<Asked> {
        let row = &self.draft.rows[at];
        if row.flip.is_some() || senses(row.kind).is_none() {
            return None;
        }
        let plain = MateRow {
            flip: Some(false),
            ..row.clone()
        };
        let mate = self.draft.mate_of(self.read, at, &plain).ok()?.mate;
        self.asked(mate)
    }

    /// Row `at` is read `turned`.
    fn turn(&mut self, at: usize, turned: bool) {
        self.draft.rows[at].opens = Some(turned);
    }

    /// Row `at` opens `turned`, which its controls then show.
    fn open(&mut self, at: usize, turned: bool) {
        self.turn(at, turned);
        self.out.opens.push((at, turned));
    }

    /// **What is left of a mate the bundle holds, by its rows `pairs`**: as
    /// the bundle holds it while all of them stand as loaded, and otherwise
    /// its pairs made one again, a pair that no longer joins a mate of its
    /// own.
    ///
    /// A pair given another entity or another sense is asked whether the one
    /// mate still holds it; one that only its offset or a removal beside it
    /// touches is not, so that a mate whose bodies' angles have parted since
    /// can still be edited.
    ///
    /// A pair whose sense the mate did not read is read the way round it
    /// stands: where the pairs before it put the copy while the mate is
    /// whole, and where the copy is once a pair of it has left, whose own
    /// sense the mate may then read.
    fn loaded_mate(&mut self, pairs: &[usize]) -> Result<(), PlacementError> {
        let (doc, ..) = self.read;
        let first = pairs[0];
        let rows: Vec<&MateRow> = pairs.iter().map(|&at| &self.draft.rows[at]).collect();
        let whole = rows[0].mate_is_whole(&self.draft.rows);
        let id = rows[0].loaded();
        let stood_off = self.draft.wholes.iter().find(|off| Some(off.id) == id);
        let as_held = whole_as_loaded(&rows)
            && stood_off.is_none_or(WholeOffset::as_written)
            && rows.iter().all(|row| row.as_written());
        let stood_off = stood_off.and_then(|off| off.by.clone());
        let held = (self.draft.door.base.constraints.iter())
            .find(|c| Some(c.id) == id)
            .and_then(Constraint::mate);
        if let (Some(mate), true) = (held, as_held) {
            self.out.mates.push(ProposedMate {
                mate: mate.clone(),
                rows: pairs.to_vec(),
                says: vec![1; pairs.len()],
                on: Vec::new(),
                to: Vec::new(),
            });
            return Ok(());
        }
        let mut one: Option<ProposedMate> = None;
        let mut stray = Vec::new();
        for &at in pairs {
            if let Some(plain) = self.unturned(at) {
                let stands = match &one {
                    Some(one) if whole => self.asked(one.mate.clone()).map(|one| one.stands()),
                    _ => self.stands(),
                };
                if let Some(turned) = stands.and_then(|at| plain.turned_at(at)) {
                    if whole {
                        self.turn(at, turned);
                    } else {
                        self.open(at, turned);
                    }
                }
            }
            let next = self.mate(at)?;
            let Some(held) = one else {
                one = Some(next);
                continue;
            };
            let as_loaded =
                (held.rows.iter().chain([&at])).all(|&at| self.draft.rows[at].as_loaded());
            let made = if as_loaded {
                joined_as_written(doc, &held, &next)
            } else {
                let joined = joined(self.read, &held, &next).ok().flatten();
                joined.map(|joined| self.made(at, joined))
            };
            one = Some(made.unwrap_or_else(|| {
                stray.push(next);
                held
            }));
        }
        let mut one = one.into_iter().collect::<Vec<_>>();
        if let (Some(by), Some(one)) = (stood_off, one.first_mut()) {
            match self.stood_off(first, one, &by) {
                Some(to) => one.mate.to = to,
                None => self.out.offsets_gone.push(by),
            }
        }
        self.out.mates.extend(one.into_iter().chain(stray));
        Ok(())
    }

    /// The one mate of `joined`, whose second is row `at`'s: read for the way
    /// it looks alone, the row's offset goes.
    fn made(&mut self, at: usize, joined: Joined) -> ProposedMate {
        if joined.says == SaysSecond::Facing {
            let offset = self.draft.rows[at].offset().cloned();
            self.out.offsets_gone.extend(offset);
        }
        joined.one
    }

    /// **Row `at`, which is no pair of a mate yet**: joined to the first mate
    /// before it that it repeats an equation of, in the first of
    /// [`Self::ways_round`] that makes one mate of the two; or a mate of its
    /// own. Where the two parts differ that way is the nearer: turned past a
    /// right angle, the two ask the copy to face opposite ways and make none.
    fn new_row(&mut self, at: usize) -> Result<(), PlacementError> {
        let (doc, ..) = self.read;
        let next = self.mate(at)?;
        let kind = |mate: &ProposedMate| editor_core::mate::pin::side_kind(doc, &mate.mate.on);
        // A datum's near side is a role of its own frame, and no cut.
        let beside = (self.out.mates.iter())
            .position(|mate| {
                let kinds: Vec<VarKind> = [mate, &next].into_iter().filter_map(kind).collect();
                repeat_an_equation(&kinds)
            })
            .filter(|_| !self.draft.datum);
        let ways = self.ways_round(at, beside, &next);
        for way in ways
            .iter()
            .copied()
            .map(Some)
            .chain(ways.is_empty().then_some(None))
        {
            if let Some(turned) = way {
                self.turn(at, turned);
            }
            let next = self.mate(at)?;
            if let Some(nth) = beside
                && let Ok(Some(made)) = joined(self.read, &self.out.mates[nth], &next)
            {
                self.out.mates[nth] = self.made(at, made);
                if let Some(turned) = way {
                    self.open(at, turned);
                }
                return Ok(());
            }
        }
        if let Some(&turned) = ways.first() {
            self.open(at, turned);
        }
        let next = self.mate(at)?;
        self.out.mates.push(next);
        Ok(())
    }

    /// **The ways round row `at` may be read, given no sense**, the likelier
    /// first; empty where nothing before it says, and it reads as its kind
    /// opens.
    ///
    /// Where a mate before it fixes its direction, or one struck out that
    /// stood the copy as it is, it is the way it stands with that mate in
    /// place. Beside the mate `beside` that it makes one mate with (`next` is
    /// the row as it reads now), whose copy may still turn to it, both ways
    /// are tried: an axis, read off an edge that runs either way, first the
    /// way it stands; and two faces first level, unless they look at each
    /// other already or [`Self::level_is_inside`], and else against each
    /// other. Two faces or edges read for the way they look beside an axis
    /// have one way, the one that fits them about it
    /// ([`Self::fits_opposed`]).
    fn ways_round(&self, at: usize, beside: Option<usize>, next: &ProposedMate) -> Vec<bool> {
        let (doc, _, tol) = self.read;
        let Some(plain) = self.unturned(at) else {
            return Vec::new();
        };
        let leaving = (0..at).filter(|&before| {
            let row = &self.draft.rows[before];
            row.struck && !row.unread && !row.incomplete()
        });
        let leaving = leaving.filter_map(|before| self.mate(before).ok());
        let fixed = (self.out.mates.iter().cloned().chain(leaving)).find_map(|mate| {
            let mate = self.asked(mate.mate)?;
            mate.agreeing(&plain, tol)?;
            plain.turned_at(mate.stands())
        });
        if let Some(turned) = fixed {
            return vec![turned];
        }
        let beside = beside.map(|nth| &self.out.mates[nth]);
        if let Some(mate) = beside
            && facing(self.read, mate, next).is_some()
        {
            let turned = (self.fits_opposed(at, mate)).or_else(|| {
                let stands = self.asked(mate.mate.clone())?.stands();
                plain.turned_at(stands)
            });
            return vec![turned.unwrap_or(false)];
        }
        let Some(mate) = beside.filter(|mate| {
            joined_as_written(doc, mate, next).is_some()
                || joined_as_written(doc, next, mate).is_some()
        }) else {
            return Vec::new();
        };
        let stands = self.asked(mate.mate.clone()).map(|mate| mate.stands());
        let turned = stands.and_then(|at| plain.turned_at(at));
        let turned = match self.draft.rows[at].kind {
            VarKind::Plane => turned == Some(true) || self.level_is_inside(at, mate),
            _ => turned.unwrap_or(false),
        };
        vec![turned, !turned]
    }

    /// **Whether two faces beside `mate`'s axis fit about it set against each
    /// other**: they do where the axis lies behind one of them and before the
    /// other, as behind a shaft's flat and before its hub's, and else level.
    /// `None` where the axis runs through either face's plane, where neither
    /// way fits better, and of edges: those take the nearer turn.
    fn fits_opposed(&self, at: usize, mate: &ProposedMate) -> Option<bool> {
        if self.draft.rows[at].kind != VarKind::Plane {
            return None;
        }
        let held = self.asked(mate.mate.clone())?;
        let faces = self.asked(self.mate(at).ok()?.mate)?;
        let ((axis_on, axis_to), (on, to)) = (held.poses()?, faces.poses()?);
        // Drawn, the copy's own face stands where the copy does.
        let drawn = self.stands()?.inverse().ok()?;
        let into_copy = |end| drawn.transform_point(end);
        let ahead = |axis: &PoseValue<f64>, face: &PoseValue<f64>, side, own: &dyn Fn(_) -> _| {
            let line = match axis {
                PoseValue::Axis(line) => *line,
                PoseValue::Pivot { point, dir } => pose::AxisLine::through(*point, *dir),
                _ => return None,
            };
            // Read level with the face's middle, since one that leans stands
            // further from the axis at one end.
            let middle = middle_of(self.draft, self.read, at, side).map_or(line.foot(), own);
            let off = -pose::pose_distance(face, line.foot_of(middle))?;
            (off.abs() > self.read.2.eps()).then_some(off > 0.0)
        };
        let own = ahead(axis_on, on, MateSide::On, &into_copy)?;
        let met = ahead(axis_to, to, MateSide::To, &|end| end)?;
        // `to` is as the mate equates it, turned where the row reads so.
        Some((own != met) != self.draft.rows[at].flip())
    }

    /// **Whether the two faces of row `at`, brought level beside `mate`, put
    /// one body in the other**: both bodies then lie behind the one plane, so
    /// they do where the two faces share area. A block's side level with the
    /// side of the plate it rests on shares none, being above it; its back
    /// level with the wall beside it does.
    ///
    /// It is asked where the copy stands along the line that the two mates
    /// leave it, while the pair before then meets there; a copy drawn off
    /// the end of what it is to rest on is slid along to the middle first.
    /// What the pair before sinks the copy by with an offset of its own is
    /// not this pair's doing, so it is asked with that taken out too, and
    /// level is inside only where it is so both ways. It is always asked
    /// without an offset of this one's.
    ///
    /// Two whose parts' angles differ are asked about with this row's faces
    /// quite level, and the pair before off by the difference: tilted, they
    /// share no area anywhere.
    ///
    /// Where a reading decides nothing, or a face is not known, level is not
    /// inside, and the pair before is taken to meet where the copy stands.
    /// Of a floor in pieces, the middle is that of the piece picked: it
    /// answers for there, and not for where a copy off that piece stands.
    fn level_is_inside(&self, at: usize, mate: &ProposedMate) -> bool {
        let held = match mate.rows[..] {
            [row] if self.draft.rows[row].kind == VarKind::Plane => Some(row),
            _ => None,
        };
        let bare = held.and_then(|row| {
            let bare = MateRow {
                offset: None,
                ..self.draft.rows[row].clone()
            };
            self.draft.mate_of(self.read, row, &bare).ok()
        });
        let level = |mate| self.brought_level(at, mate, true);
        let inside = |motion| self.share_area(at, motion) == Some(true);
        let rested = bare
            .as_ref()
            .and_then(|bare| self.brought_level(at, bare, false));
        let Some(((row, rested), bare)) = held.zip(rested).zip(bare.as_ref().and_then(level))
        else {
            return level(mate).is_some_and(inside);
        };
        let along = match self.share_area(row, rested) {
            Some(false) => self.to_the_middle(at, row, rested),
            _ => None,
        };
        let there = |motion: RigidMotion<f64>| match along {
            Some(along) => motion.translated(along).ok(),
            None => Some(motion),
        };
        [level(mate), Some(bare)]
            .into_iter()
            .all(|motion| motion.and_then(there).is_some_and(inside))
    }

    /// Where the copy goes from where it is drawn, with row `at`'s two faces
    /// level beside `mate`; `None` where no one mate brings them so. Where the
    /// parts' angles differ, `whole` holds this row's rather than `mate`'s.
    fn brought_level(
        &self,
        at: usize,
        mate: &ProposedMate,
        whole: bool,
    ) -> Option<RigidMotion<f64>> {
        let level = MateRow {
            flip: Some(false),
            offset: None,
            ..self.draft.rows[at].clone()
        };
        let level = self.draft.mate_of(self.read, at, &level).ok()?;
        let mut one = joined(self.read, mate, &level).ok()??;
        if whole
            && matches!(one.says, SaysSecond::Near)
            && let Ok(Some(other)) = joined(self.read, &level, mate)
        {
            one = other;
        }
        let from = self.stands()?.inverse().ok()?;
        self.asked(one.one.mate)?.stands().compose(from).ok()
    }

    /// Whether the two faces of row `row` share area once the copy goes by
    /// `motion` ([`pncad::select::faces_share_area`]).
    fn share_area(&self, row: usize, motion: RigidMotion<f64>) -> Option<bool> {
        let (_, ev, tol) = self.read;
        let (on, own) = face_of(self.draft, self.read, row, MateSide::On)?;
        let (to, met) = face_of(self.draft, self.read, row, MateSide::To)?;
        pncad::select::faces_share_area(ev, (on, &own), (to, &met), &motion, tol).ok()?
    }

    /// **How far the copy slides, once it goes by `motion`, for the faces of
    /// row `held` to stand middle on middle** along the line that they leave
    /// with row `at`'s. The middle is that of a face's corners.
    fn to_the_middle(&self, at: usize, held: usize, motion: RigidMotion<f64>) -> Option<Vec3<f64>> {
        let up = |row| Some(self.asked(self.mate(row).ok()?.mate)?.heads()?.1.get());
        let line = up(held)?.cross(up(at)?);
        let middle = |side, stands: &dyn Fn(Point3<f64>) -> Point3<f64>| {
            let (on, face) = face_of(self.draft, self.read, held, side)?;
            let edges = pncad::select::boundary_corners(self.read.1, on, &[], &face).ok()?;
            let ends = edges.iter().flat_map(|edge| &edge.ends);
            let along = ends.map(|(_, end)| (stands(*end) - Point3::origin()).dot(line));
            let [low, high] = along.fold(None, |reach: Option<[f64; 2]>, at| {
                let [low, high] = reach.unwrap_or([at, at]);
                Some([low.min(at), high.max(at)])
            })?;
            Some(pncad::geom_core::mid_param(low, high))
        };
        let own = middle(MateSide::On, &|end| motion.transform_point(end))?;
        let by = middle(MateSide::To, &|end| end)? - own;
        Some(line * (by / line.dot(line)))
    }

    /// **`mate`'s `to`, what is left of the mate row `first` is a pair of,
    /// stood off by `by`** as the whole was: along its own direction, the
    /// way the whole's ran. `None` where no row left runs along it. `first`
    /// is its first row.
    fn stood_off(
        &self,
        first: usize,
        mate: &ProposedMate,
        by: &Formula,
    ) -> Option<RoleRead<Operand>> {
        let (doc, ..) = self.read;
        let kind = editor_core::mate::pin::side_kind(doc, &mate.mate.on)?;
        let role = offset_role(kind)?;
        let signed = if self.runs_as_the_whole(first, mate, kind)? {
            by.clone()
        } else {
            negated(by).ok()?
        };
        let (bare, own) = read_offset(&as_mating(doc, &mate.mate).to, role);
        let by = match own {
            Some(own) => Formula::add(own, signed).ok()?,
            None => signed,
        };
        Some(offset_read(bare, role, by))
    }

    /// Whether `mate`, of `kind`, runs the way the whole mate that its first
    /// row `first` was a pair of ran along its own direction; `None` where it
    /// runs along another.
    fn runs_as_the_whole(&self, first: usize, mate: &ProposedMate, kind: VarKind) -> Option<bool> {
        let head = &self.draft.rows[first];
        let pair = head.pair.as_ref()?;
        if kind == pair.kind {
            return Some(true);
        }
        if pair.nth == 0 {
            // A mate that holds a sense runs as its held pose does; in one
            // that holds none, that pose is turned over where it is opposed.
            return Some(holds_sense(pair.kind) || !head.flip());
        }
        if pair.kind != VarKind::Pivot {
            return None;
        }
        // The plane a pivot's axis was cut by: along the axis or against it.
        let (at, axis) =
            (self.draft.rows[..first].iter().enumerate()).rfind(|(_, row)| row.pairs_with(head))?;
        let plain = MateRow {
            flip: Some(false),
            ..axis.clone()
        };
        let axis = self.draft.mate_of(self.read, at, &plain).ok()?.mate;
        let axis = self.asked(axis)?;
        let plane = self.asked(mate.mate.clone())?;
        let along = axis.heads()?.1.get().dot(plane.heads()?.1.get());
        Some((along > 0.0) != head.flip())
    }
}

/// The face or the edge that row `row` reads on `side`, by a named plane's name too,
/// and where it is drawn.
fn face_of(
    draft: &DraftInputs,
    (doc, ev, _): Landed<'_>,
    row: usize,
    side: MateSide,
) -> Option<(pncad::select::At, StableName)> {
    let held = draft.rows[row].side(side).seat(MateSeat::One)?;
    let named = match held {
        SeatHold::Written(read, SeatReads::Var(_), given) => {
            let mut behind = face_pose(&read.read).clone();
            while let Operand::Var(var) = behind {
                behind = match doc.defining_operand(var) {
                    // A variable that nothing defines reads no face.
                    Operand::Var(same) if same == var => return None,
                    by => face_pose(&by).clone(),
                };
            }
            let own = DrawnBody::new(draft.door.placement, 0);
            let behind = RoleRead::plain(behind);
            let reads = SeatReads::of(doc, &behind, (side == MateSide::On).then_some(own));
            Some(SeatHold::Written(behind, reads, *given))
        }
        _ => None,
    };
    let (face, on) = named.as_ref().unwrap_or(held).drawn()?;
    Some((crate::marks::named_at(ev, on)?, face.clone()))
}

/// The mean of the corners of the face, or of the ends of the edge, that row
/// `row` reads on `side`, where it is drawn.
fn middle_of(
    draft: &DraftInputs,
    read: Landed<'_>,
    row: usize,
    side: MateSide,
) -> Option<Point3<f64>> {
    let (on, face) = face_of(draft, read, row, side)?;
    let edges = pncad::select::boundary_corners(read.1, on, &[], &face).ok()?;
    let ends: Vec<_> = (edges.iter())
        .flat_map(|edge| edge.ends.iter().map(|(_, end)| *end - Point3::origin()))
        .collect();
    let sum = ends
        .iter()
        .fold(Vec3::new(0.0, 0.0, 0.0), |sum, end| sum + *end);
    (!ends.is_empty()).then(|| Point3::origin() + sum * (1.0 / ends.len() as f64))
}

/// `by` the other way: a number as the number, in its unit, and any other
/// formula negated as it is written.
fn negated(by: &Formula) -> Result<Formula, pncad::document::DimensionError> {
    match by
        .as_quantity()
        .filter(|number| number.distribution().is_none())
    {
        Some(number) => Formula::literal_with_unit(-number.value(), by.dim(), number.unit()),
        None => Formula::neg(by.clone()),
    }
}

/// [`PlacementProposal::names_gone`] of `mates`.
pub(super) fn names_gone(
    draft: &DraftInputs,
    doc: &Doc<ProfileProgram>,
    mates: &[ProposedMate],
) -> Vec<VarId> {
    fn names(doc: &Doc<ProfileProgram>, read: &Operand, out: &mut Vec<VarId>) {
        match written_side(doc, read) {
            Operand::Var(var) if doc.var_name(var).is_some() => out.push(var),
            Operand::Pose(def) => {
                for (_, read, _, _) in def.reads() {
                    names(doc, read, out);
                }
            }
            _ => {}
        }
    }
    let named = |side: &RoleRead<Operand>| {
        let mut out = Vec::new();
        names(doc, &side.read, &mut out);
        out
    };
    let mut gone = Vec::new();
    for mate in mates {
        for (side, now) in [(MateSide::On, &mate.mate.on), (MateSide::To, &mate.mate.to)] {
            let now = named(now);
            for row in mate.rows.iter().map(|&at| &draft.rows[at]) {
                let was = row.side(side).written().map(|(read, _)| named(read));
                for var in was.into_iter().flatten() {
                    if !now.contains(&var) && !gone.contains(&var) {
                        gone.push(var);
                    }
                }
            }
        }
    }
    gone
}

/// [`PlacementProposal::apart`] of `mates`.
pub(super) fn pairs_apart(
    draft: &DraftInputs,
    read: Landed<'_>,
    mates: &[ProposedMate],
) -> Vec<Apart> {
    let asked = |row: &MateRow, at| {
        let pair = draft.mate_of(read, at, row).ok()?;
        draft.asked(read, pair.mate)
    };
    // The points of a mate of two frames, each through an axis and a point.
    let points = |mate: &Mate<Formula>| {
        let point = |side: &RoleRead<Operand>| {
            let frame = match side.read {
                Operand::Var(var) => read.0.defining_operand(var),
                _ => side.read.clone(),
            };
            match frame {
                Operand::Pose(def) => match *def {
                    PoseDef::Through { point, .. } => Some(point),
                    _ => None,
                },
                _ => None,
            }
        };
        let points = Mate {
            on: point(&mate.on)?,
            to: point(&mate.to)?,
            ..mate.clone()
        };
        draft.asked(read, points)
    };
    // Where the copy is drawn, which its own entities are read at.
    let drawn = pncad::document::SolvedPoses::of(read.0, read.1).relative(draft.door.placement);
    // What two faces or two edges read for the way they look alone leave
    // between them: where the parts put them. Of two that are not parallel it
    // is asked of the middle of the copy's, on its axis where it is read for
    // one.
    let between = |whole: &Asked, at: usize| {
        let row = &draft.rows[at];
        let as_kind = |kind| {
            let read_so = MateRow {
                kind,
                offset: None,
                ..row.clone()
            };
            asked(&read_so, at)
        };
        let (pair, of) = (as_kind(VarKind::Plane).map(|pair| (pair, ApartOf::Faces)))
            .or_else(|| Some((as_kind(VarKind::Axis)?, ApartOf::Lines)))?;
        let middle = (middle_of(draft, read, at, MateSide::On).zip(drawn))
            .and_then(|(middle, at)| Some(at.inverse().ok()?.transform_point(middle)));
        // A round wall's middle is off its axis.
        let own = match pair.poses()?.0 {
            PoseValue::Plane { normal, offset } => {
                middle.unwrap_or_else(|| PoseValue::plane_foot(*normal, *offset))
            }
            PoseValue::Axis(line) => middle.map_or(line.foot(), |middle| line.foot_of(middle)),
            _ => return None,
        };
        Some((whole.leaves_off(&pair, own, read.2), of))
    };
    let mut apart = Vec::new();
    for mate in mates {
        let Some(whole) = draft.asked(read, mate.mate.clone()) else {
            continue;
        };
        let (rows, single) = match &mate.rows[..] {
            &[row] => (vec![row], true),
            rows => (rows[1..].to_vec(), false),
        };
        for at in rows {
            let row = &draft.rows[at];
            let pair = if single {
                points(&mate.mate)
            } else {
                asked(row, at)
            };
            let either = !single && row.sense_follows();
            let gap = pair.and_then(|pair| whole.leaves_apart(&pair, either, drawn, read.2));
            let (angle, mut distance) = match gap {
                Some(Gap::Angle(by)) => (Some(by), None),
                Some(Gap::Distance(by)) => (None, Some(by)),
                None => (None, None),
            };
            let mut of = if single {
                ApartOf::Points
            } else {
                ApartOf::Pair
            };
            if !single
                && row.kind == VarKind::Direction
                && let Some((by, looks)) = between(&whole, at)
            {
                distance = by;
                of = looks;
            }
            if angle.is_some() || distance.is_some() {
                apart.push(Apart {
                    row: at,
                    angle,
                    distance,
                    of,
                });
            }
        }
    }
    apart
}
