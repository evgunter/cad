//! **The every-op census harness**: an operand and a partner run through
//! ∪, ∩ and ∖ in both operand orders, each outcome held to what a census
//! holds it to — a typed refusal that is never a kernel invariant, or a
//! body measured against its volume oracle — and the ops that build held
//! to one shared `V(O ∩ B)` by inclusion–exclusion. The censuses over
//! spline operands (`spline_spiric_operands`,
//! `spline_subtract_intersect_census`) share it, so the measure, its band
//! and the inclusion–exclusion check are one reading.

use geom_core::Tol;
use topo::{AtRestBody, BooleanError, BooleanResult, Operand};

/// **The resolution (mean boundary displacement, m) every body here is
/// measured at**: the finer of [`FINE_RESOLUTION`] and the row's ε, the
/// finest a row measures any body to (`ResolutionFinerThanEps`).
pub fn resolution() -> f64 {
    FINE_RESOLUTION.max(Tol::witness().eps())
}

/// The resolution a trimmed spline wall's bracket lies within [`band`]
/// at, wherever ε allows it. A resolution is a mean displacement of the
/// boundary, so the bracket it leaves grows with the area a quadrature
/// lane measures, whatever the volume: the lofted cylinder less a brick
/// across its wall reads ± 7.6e-6 at 1e-6 m and ± 1.7e-6 at 3e-7 m,
/// against a band of 6.2e-6. At the 1e-6 row ε is the finer bound.
const FINE_RESOLUTION: f64 = 3e-7;

/// What [`measure`] says of a bracket wider than its band.
const WIDER_THAN_ITS_BAND: &str = "a bracket wider than its band";

/// The 1e-6 row alone.
pub const COARSE: &[f64] = &[1e-6];

/// **How a result the census cannot measure to its band stops** at the
/// rows it is pinned at ([`Unmeasured`]), or, for [`Stops::InBand`], the
/// band a result that does measure to it is held to there.
#[derive(Clone, Copy, Debug)]
pub enum Stops {
    /// Its bracket is wider than its band: the reading is returned with
    /// its own pad, so its oracle still holds it within that bracket.
    Wide,
    /// The measure stops with a panic saying this, whatever the volume.
    Panics(&'static str),
    /// Its bracket is within its band: held to [`band`] itself where
    /// [`measure`] would accept a bracket as wide as ε over the boundary,
    /// so a later loosening that a met measure still allows goes red.
    InBand,
}

/// **The results a census builds and cannot measure to its band**, each
/// by its measure's name, the ε rows it stops at and how
/// (`work/sectarms/a-census-band-asks-a-resolution-finer-than-the-coarse-rows-tolerance.md`).
/// At those rows [`result_volume`] holds each to stopping there, and at
/// any other row it is measured like any other result, so a pin goes red
/// the day its result is measured to the band. Each census holds its own
/// table and asks [`Unmeasured::all_read`] at its end, so a pin whose
/// name no result of this row carries is red too.
///
/// It also keeps the cases the row ran ([`Unmeasured::ran`]), which
/// [`Unmeasured::all_read_of`] holds to the row's [`Rows`], so a row
/// that ran nothing, a misspelt case name, is red.
pub struct Unmeasured {
    cells: &'static [(&'static str, &'static [f64], Stops)],
    read: std::cell::RefCell<Vec<bool>>,
    ran: std::cell::RefCell<Vec<String>>,
}

impl Unmeasured {
    /// The pins `cells`, none yet read.
    pub fn new(cells: &'static [(&'static str, &'static [f64], Stops)]) -> Self {
        Self {
            cells,
            read: std::cell::RefCell::new(vec![false; cells.len()]),
            ran: std::cell::RefCell::new(Vec::new()),
        }
    }

    /// Records that the row ran the case `case` (some op of it).
    pub fn ran(&self, case: &str) {
        self.ran.borrow_mut().push(case.to_owned());
    }

    /// How the result `what` stops at this row, if it is pinned at it.
    fn at(&self, what: &str) -> Option<Stops> {
        let eps = Tol::witness().eps();
        let i = self.cells.iter().position(|&(cell, rows, _)| {
            what.starts_with(cell) && test_utils::kernel_limit::at_row(eps, rows)
        })?;
        self.read.borrow_mut()[i] = true;
        Some(self.cells[i].2)
    }

    /// # Panics
    ///
    /// Where a pin at this row named no result the census read.
    pub fn all_read(&self) {
        self.all_read_of(&Rows::All);
    }

    /// [`Self::all_read`] over the pins a census row runs ([`Rows`]): a
    /// row that runs part of a census answers for the pins of that part.
    /// And the row ran what it names ([`Rows::assert_ran`]).
    ///
    /// # Panics
    ///
    /// Where a pin of `rows` at this row named no result the census read,
    /// or the row did not run what it names.
    pub fn all_read_of(&self, rows: &Rows) {
        rows.assert_ran(&self.ran.borrow());
        let eps = Tol::witness().eps();
        let read = self.read.borrow();
        for (&(cell, at, _), &was) in self.cells.iter().zip(read.iter()) {
            let (case, op) = cell.rsplit_once(" / ").unwrap_or((cell, ""));
            if !rows.runs(case, op) {
                continue;
            }
            assert!(
                was || !test_utils::kernel_limit::at_row(eps, at),
                "{cell}: pinned at ε = {eps:e}, and no result of this row carries the name"
            );
        }
    }
}

/// The six ops' names, in [`six_runs`]' order.
pub const SIX: [&str; 6] = ["O∪B", "B∪O", "O∩B", "B∩O", "O∖B", "B∖O"];

/// **A case's six ops in the four parts a split census row runs**, each
/// led by `O∩B`. [`assert_one_meet`] holds every op's implied `V(O ∩ B)`
/// to the first one's, so a part led by `O∩B` holds its ops to the same
/// reading every other part does.
pub const PARTS: [&[&str]; 4] = [
    &["O∩B", "O∪B"],
    &["O∩B", "B∪O"],
    &["O∩B", "O∖B"],
    &["O∩B", "B∩O", "B∖O"],
];

/// **Which part of a census a test row runs.** A census too long for one
/// test (the nightly stops a test at 30 minutes) runs as several rows,
/// each its own `#[test]`: whole cases by name, and the dearest cases a
/// part of their ops at a time ([`PARTS`]). What each case and op is held
/// to does not change.
pub enum Rows {
    /// Every case, every op.
    All,
    /// Every op of each case `whole` names, and of a case `except` does
    /// not name if `whole` is empty.
    Cases {
        /// The cases run whole (all, where empty).
        whole: &'static [&'static str],
        /// Cases left to other rows.
        except: &'static [&'static str],
    },
    /// The ops `ops` (in this order) of the one case `case`.
    Part {
        /// The case.
        case: &'static str,
        /// Its ops, the first one leading [`assert_one_meet`].
        ops: &'static [&'static str],
    },
}

impl Rows {
    /// The ops this row runs of the case `case`, in order: none where the
    /// case is another row's.
    pub fn ops_of(&self, case: &str) -> &'static [&'static str] {
        match self {
            Rows::All => &SIX,
            Rows::Cases { whole, except } => {
                let named = if whole.is_empty() {
                    !except.contains(&case)
                } else {
                    whole.contains(&case)
                };
                if named { &SIX } else { &[] }
            }
            Rows::Part { case: c, ops } => {
                if *c == case {
                    ops
                } else {
                    &[]
                }
            }
        }
    }

    /// **The row ran what it names**, `ran` being the cases it ran: a
    /// part row its one case, a row of named cases each of them, and any
    /// other row at least one case. A row a census skips at this ε (a
    /// part row at 1e-12, a one-op row elsewhere) never calls a census,
    /// so this holds every row at the ε it is meant for.
    ///
    /// # Panics
    ///
    /// Where it did not: a case name no case of the census carries runs
    /// nothing, and would pass having built nothing.
    pub fn assert_ran(&self, ran: &[String]) {
        let eps = Tol::witness().eps();
        let named: &[&str] = match self {
            Rows::Part { case, .. } => core::slice::from_ref(case),
            Rows::Cases { whole, .. } => whole,
            Rows::All => &[],
        };
        for case in named {
            assert!(
                ran.iter().any(|r| r == case),
                "{case}: the row names it, and ran no case of that name at ε = {eps:e}"
            );
        }
        assert!(!ran.is_empty(), "the row ran no case at ε = {eps:e}");
    }

    /// Whether this row runs the op `op` of `case` (any op, where `op` is
    /// empty).
    pub fn runs(&self, case: &str, op: &str) -> bool {
        let ops = self.ops_of(case);
        if op.is_empty() {
            !ops.is_empty()
        } else {
            ops.contains(&op)
        }
    }
}

/// Whether this run is the ε 1e-12 row. There a census's dearest cases
/// run one op per row, because their six ops together take minutes and
/// the light row of the rest would otherwise outrun the nightly cap
/// (`work/sectarms/the-lofted-cylinders-cut-booleans-take-minutes-each-at-eps-1e-12.md`).
pub fn at_1e_12() -> bool {
    test_utils::kernel_limit::at_row(Tol::witness().eps(), &[test_utils::least_eps()])
}

/// Each op alone, as one-op parts ([`Rows::Part`]): [`SIX`]' names in
/// the order of the rows that run them at ε 1e-12.
pub const ONE_OP: [&[&str]; 6] = [&["O∩B"], &["B∩O"], &["O∪B"], &["B∪O"], &["O∖B"], &["B∖O"]];

/// **At ε 1e-12 only, one row per op** ([`ONE_OP`]) of each case named,
/// each row its own `#[test]` that builds its op's two operands and that
/// op through `$census`, a census's runner of one [`Rows`]: the rows a
/// census's dearest cases take where one op of theirs alone is dear.
/// Elsewhere each row runs nothing, its case being another row's.
macro_rules! one_op_rows {
    ($census:ident; $($module:ident => $case:expr;)*) => {$(
        mod $module {
            use super::$census;
            use $crate::common::op_census::{ONE_OP, Rows, at_1e_12};
            fn one(ops: &'static [&'static str]) {
                if at_1e_12() {
                    $census(&Rows::Part { case: $case, ops });
                }
            }
            #[test]
            fn o_meet_b() {
                one(ONE_OP[0]);
            }
            #[test]
            fn b_meet_o() {
                one(ONE_OP[1]);
            }
            #[test]
            fn o_union_b() {
                one(ONE_OP[2]);
            }
            #[test]
            fn b_union_o() {
                one(ONE_OP[3]);
            }
            #[test]
            fn o_less_b() {
                one(ONE_OP[4]);
            }
            #[test]
            fn b_less_o() {
                one(ONE_OP[5]);
            }
        }
    )*};
}
pub(crate) use one_op_rows;

/// How far a volume `v` may read from its oracle beyond the brackets.
pub fn band(v: f64) -> f64 {
    1e-6 * v.abs().max(1.0)
}

/// `body`'s volume at [`resolution`] and its bracket's half-width, the
/// bracket asserted to lie within [`band`] wherever the run's ε lets a
/// measure reach it. A met measure brackets within its resolution over
/// the boundary already, so the assertion reads `ε` over the boundary
/// as its floor, which only binds at the 1e-6 row, where nothing finer
/// than ε is defined: there it holds by the measure being met, and at
/// the finer rows a bracket past [`band`] is red.
///
/// # Panics
///
/// Where the measure refuses or its bracket is wider than its band.
pub fn measure(what: &str, body: &AtRestBody<f64>) -> (f64, f64) {
    let tol = Tol::witness();
    let m = topo::test_support::volume_at(what, body, tol, resolution());
    let most = band(m.volume).max(tol.eps() * m.surface_area);
    assert!(
        m.volume_pad <= most,
        "{what}: V = {} ± {:e}, {WIDER_THAN_ITS_BAND} {most:e}",
        m.volume,
        m.volume_pad,
    );
    (m.volume, m.volume_pad)
}

/// The refusals that name a broken kernel rather than an input or a
/// frontier.
pub fn kernel_invariant(e: &BooleanError) -> bool {
    matches!(
        e,
        BooleanError::ClassificationInvariant { .. } | BooleanError::JoinDesync { .. }
    ) || matches!(e, BooleanError::Join(j) if matches!(j.error(), topo::JoinError::SectionInvariant { .. }))
}

/// Which region of the two operands an op keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keep {
    /// `O ∪ B`.
    Union,
    /// `O ∩ B`.
    Meet,
    /// `O ∖ B`.
    OLessB,
    /// `B ∖ O`.
    BLessO,
}

impl Keep {
    /// The op's slot in a `[∪, ∩, O ∖ B, B ∖ O]` closed-form row.
    pub fn slot(self) -> usize {
        match self {
            Keep::Union => 0,
            Keep::Meet => 1,
            Keep::OLessB => 2,
            Keep::BLessO => 3,
        }
    }

    /// Whether a point in `O` (`in_o`) and in `B` (`in_b`) is kept.
    pub fn holds(self, in_o: bool, in_b: bool) -> bool {
        match self {
            Keep::Union => in_o || in_b,
            Keep::Meet => in_o && in_b,
            Keep::OLessB => in_o && !in_b,
            Keep::BLessO => in_b && !in_o,
        }
    }

    /// `V(O ∩ B)` from the op's volume `got`, given `V(O)` and `V(B)`.
    pub fn meet(self, vo: f64, vb: f64, got: f64) -> f64 {
        match self {
            Keep::Union => vo + vb - got,
            Keep::Meet => got,
            Keep::OLessB => vo - got,
            Keep::BLessO => vb - got,
        }
    }
}

/// One op of a case: its name, its two operands in order, what it keeps,
/// and its outcome.
pub struct Run<'a> {
    /// `"O∪B"`, `"B∖O"`, …
    pub op: &'static str,
    /// The operands, in the order the op took them.
    pub pair: [&'a AtRestBody<f64>; 2],
    /// The region it keeps.
    pub keep: Keep,
    /// What it returned.
    pub got: Result<BooleanResult<f64>, BooleanError>,
}

/// The six ops of `o` and `b`: ∪, ∩ and ∖, each in both operand orders.
pub fn six_runs<'a>(
    o: &'a AtRestBody<f64>,
    b: &'a AtRestBody<f64>,
) -> impl Iterator<Item = Run<'a>> {
    runs("", o, b, &SIX)
}

/// The ops of `o` and `b` that `ops` names ([`SIX`]' names), in its
/// order, each run when the iterator reaches it. Each op's time goes to
/// stderr as it ends, under `case` ([`timed`]), so a row stopped by its
/// time limit still says where the time went.
///
/// # Panics
///
/// At a name that is none of the six.
pub fn runs<'a, 'n>(
    case: &'n str,
    o: &'a AtRestBody<f64>,
    b: &'a AtRestBody<f64>,
    ops: &'n [&'static str],
) -> impl Iterator<Item = Run<'a>> + 'n
where
    'a: 'n,
{
    let t = Tol::witness();
    ops.iter().map(move |&name| {
        let (op, pair, keep, got) = timed(&format!("{case} / {name}"), || match name {
            "O∪B" => ("O∪B", [o, b], Keep::Union, topo::union(o, b, t)),
            "B∪O" => ("B∪O", [b, o], Keep::Union, topo::union(b, o, t)),
            "O∩B" => ("O∩B", [o, b], Keep::Meet, topo::intersect(o, b, t)),
            "B∩O" => ("B∩O", [b, o], Keep::Meet, topo::intersect(b, o, t)),
            "O∖B" => ("O∖B", [o, b], Keep::OLessB, topo::subtract(o, b, t)),
            "B∖O" => ("B∖O", [b, o], Keep::BLessO, topo::subtract(b, o, t)),
            other => panic!("no op is named {other}"),
        });
        Run {
            op,
            pair,
            keep,
            got,
        }
    })
}

/// `work`, its time written to stderr under `what` as it ends: a census's
/// ops and measures, so a row the nightly stops at its time limit, whose
/// stdout lines print only at its end, still says which of its cases
/// spent the time.
pub fn timed<R>(what: &str, work: impl FnOnce() -> R) -> R {
    let start = std::time::Instant::now();
    let out = work();
    eprintln!("[census {:8.1} s] {what}", start.elapsed().as_secs_f64());
    out
}

/// A built result's volume and bracket: `0` for an empty result, and
/// for a result `pins` holds at this row, as [`Stops`] says: a wide
/// reading with its own pad, or `None` where the measure stops.
///
/// # Panics
///
/// As [`measure`]; and at a pinned row where the result is measured
/// within its band, or stops otherwise.
pub fn result_volume(what: &str, r: &BooleanResult<f64>, pins: &Unmeasured) -> Option<(f64, f64)> {
    let body = match r {
        BooleanResult::Empty => return Some((0.0, 0.0)),
        BooleanResult::Body(b) => &b.body,
    };
    timed(&format!("{what}: measured"), || {
        result_volume_of(what, body, pins)
    })
}

/// [`result_volume`] of a built body.
fn result_volume_of(what: &str, body: &AtRestBody<f64>, pins: &Unmeasured) -> Option<(f64, f64)> {
    match pins.at(what) {
        None => Some(measure(what, body)),
        Some(Stops::Wide) => {
            let m = topo::test_support::volume_at(what, body, Tol::witness(), resolution());
            assert!(
                m.volume_pad > band(m.volume),
                "{what}: pinned as {WIDER_THAN_ITS_BAND}, and it is within: V = {} ± {:e}",
                m.volume,
                m.volume_pad
            );
            Some((m.volume, m.volume_pad))
        }
        Some(Stops::InBand) => {
            let m = topo::test_support::volume_at(what, body, Tol::witness(), resolution());
            assert!(
                m.volume_pad <= band(m.volume),
                "{what}: pinned within its band {:e}, and it is wider: V = {} ± {:e}",
                band(m.volume),
                m.volume,
                m.volume_pad
            );
            Some((m.volume, m.volume_pad))
        }
        Some(Stops::Panics(says)) => {
            let eps = Tol::witness().eps();
            test_utils::pinned_red::row(
                eps,
                &[eps],
                what,
                &[what, says],
                std::panic::AssertUnwindSafe(|| {
                    let _ = measure(what, body);
                }),
            );
            None
        }
    }
}

/// **Inclusion–exclusion over the ops that built**: each `(op, V(O ∩ B),
/// pad)` it implies lies in `[0, min(V(O), V(B))]` and agrees with the
/// others within their brackets and `v_pad`, the bracket `V(O)` carries
/// when it is a measure rather than a closed form.
///
/// # Panics
///
/// Where one lies outside the range or two disagree.
pub fn assert_one_meet(name: &str, implied: &[(&str, f64, f64)], vo: f64, v_pad: f64, vb: f64) {
    let Some(&(_, first, first_pad)) = implied.first() else {
        return;
    };
    let scale = vo.max(vb);
    let slack = 1e-9 * scale + first_pad + v_pad;
    assert!(
        (-slack..=vo.min(vb) + slack).contains(&first),
        "{name}: V(O ∩ B) = {first} ± {:e} lies outside [0, min(V(O), V(B))]",
        first_pad + v_pad
    );
    for &(op, meet, pad) in implied {
        assert!(
            (meet - first).abs() <= 1e-9 * scale + pad + first_pad,
            "{name}: {op} implies V(O ∩ B) = {meet} ± {pad:e}, the others {first} ± {first_pad:e}"
        );
    }
}

/// Where a refusal names a face, that it is a face of the operand its
/// site says owns it — resolving there and not in the other — of the
/// kind it states; and where it names an edge, a spiric or spline edge
/// of its operand.
pub fn names_its_own_face(e: &BooleanError, [a, b]: [&AtRestBody<f64>; 2]) -> Result<(), String> {
    let body = |operand: Operand| match operand {
        Operand::A => a,
        Operand::B => b,
    };
    let owned = |operand: Operand, face| {
        body(operand).get_face(face).is_some() && body(operand.other()).get_face(face).is_none()
    };
    let kind_of =
        |operand: Operand, face| body(operand).face_surface(face).map(geom::Surface::kind);
    let check = |ok: bool, why: String| ok.then_some(()).ok_or(why);
    match *e {
        BooleanError::CurvedBooleanUnsupported {
            operand,
            face,
            kind,
        } => check(
            owned(operand, face) && kind_of(operand, face) == Ok(kind),
            format!("{face:?} is no {kind:?} face of {operand:?} alone"),
        ),
        BooleanError::CurvedPairUnsupported {
            operand,
            face,
            kind,
            other_face,
            other_kind,
            ..
        } => check(
            owned(operand, face)
                && kind_of(operand, face) == Ok(kind)
                && owned(operand.other(), other_face)
                && kind_of(operand.other(), other_face) == Ok(other_kind),
            format!(
                "{face:?}/{other_face:?} are not {kind:?}/{other_kind:?} faces of {operand:?} and its partner"
            ),
        ),
        BooleanError::EdgeCarrierUnsupported {
            operand,
            edge,
            face,
            face_of,
            ..
        } => check(
            matches!(
                topo::query::edge_carrier_kind(body(operand), edge),
                Some(topo::query::CurveKind::Nurbs | topo::query::CurveKind::Spiric)
            ) && owned(face_of, face),
            format!("{edge:?} of {operand:?} against {face:?} of {face_of:?}"),
        ),
        BooleanError::SplineCrossingUnsettled {
            operand,
            edge,
            face,
            face_of,
            ..
        } => check(
            topo::query::edge_carrier_kind(body(operand), edge)
                == Some(topo::query::CurveKind::Nurbs)
                && owned(face_of, face),
            format!("{edge:?} of {operand:?} against {face:?} of {face_of:?}"),
        ),
        _ => Ok(()),
    }
}
