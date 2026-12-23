//! **The boolean door's meter** (feature `door-tier3-meter`): what one
//! call through [`super::boolean_op_with`] costs, and what the at-rest
//! gate over its result costs and says.
//!
//! One tab-separated line per public call, appended to the file the
//! build names in `CAD_DOOR_TIER3_METER_OUT`. The path is fixed when the
//! crate is compiled (`option_env!`), so the kernel reads no environment
//! at run time and the caller — `scripts/door-tier3-meter.py`, which
//! names a fresh file per run and refuses an empty table — chooses the
//! sink. A build that names none (an `--all-features` build, say) leaves
//! the meter inert: it times nothing and writes nothing.
//!
//! `test op scalar faces door_µs gate_µs outcome gate_verdict solids
//! contacts census_µs census_verdict`
//!
//! `door_µs` is the whole call, the result gate included; `gate_µs` is
//! that gate's finish (`ops::gate`, [`AtRestPolicy::finish`]), zero where
//! the call reached no gate. `outcome` is `empty`, `body`, or the
//! refusal's variant name; `gate_verdict` is `ok`, `-` where no gate ran,
//! or the gate's findings. `gate_verdict` is the finish's, which confirms
//! the result's records and searches for no other meeting.
//! `census_verdict` is the full tier-3′ census over the same body and
//! records, run here and not by the door ([`super::door_census`]): `ok`,
//! `-` where the call returned no body, `panicked`, or the hash naming
//! the file beside the sink, `<sink>.bodies/<hash>.json`, that holds its
//! findings and the body they are about.
//!
//! It changes no result. A line it cannot write panics, so the table
//! never undercounts in silence.

use std::cell::RefCell;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::io::Write as _;
use std::time::{Duration, Instant};

use geom_core::{Bounds, Decide, Tol};

use super::door_census::{self, CensusReading};
use super::{BooleanError, BooleanOp, BooleanResult};
use crate::props::AtRestPolicy;

std::thread_local! {
    /// The gate reading the call in flight on this thread took.
    static GATE: RefCell<Option<GateReading>> = const { RefCell::new(None) };
}

/// Keeps the result gate's reading for the call in flight.
pub(super) fn note_gate(reading: GateReading) {
    GATE.with(|gate| *gate.borrow_mut() = Some(reading));
}

/// The gate's cost and findings over one result, as the door ran it.
pub(super) struct GateReading {
    /// Time in the gate.
    pub(super) time: Duration,
    /// `ok`, or the findings, each its `Debug` cut to 200 characters.
    pub(super) verdict: String,
}

impl GateReading {
    /// The reading of one gate run.
    pub(super) fn of<E: core::fmt::Debug>(time: Duration, verdict: Result<(), &[E]>) -> Self {
        let verdict = match verdict {
            Ok(()) => "ok".to_string(),
            Err(errors) => errors
                .iter()
                .map(|e| format!("{e:?}").chars().take(200).collect::<String>())
                .collect::<Vec<_>>()
                .join(" ; "),
        };
        Self { time, verdict }
    }
}

/// Appends one call's line.
///
/// # Panics
///
/// When the sink will not open or take the line: an instrument that
/// drops a record reports a table it did not measure.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: forwards the door's scalar to the
// census and reads no bracket of its own
#[allow(clippy::panic)]
pub(super) fn record<T: Decide + Bounds + AtRestPolicy>(
    op: BooleanOp,
    result: &Result<BooleanResult<T>, BooleanError>,
    door: Duration,
    tol: Tol,
) {
    let gate = GATE.with(|gate| gate.borrow_mut().take());
    let Some(path) = option_env!("CAD_DOOR_TIER3_METER_OUT") else {
        return;
    };
    let (faces, outcome) = match result {
        Ok(BooleanResult::Empty) => (0, "empty".to_string()),
        Ok(BooleanResult::Body(r)) => (r.body.faces().count(), "body".to_string()),
        Err(e) => (
            0,
            format!("{e:?}")
                .split(|c: char| !c.is_alphanumeric())
                .next()
                .unwrap_or("?")
                .to_string(),
        ),
    };
    let (gate_us, verdict) = gate
        .as_ref()
        .map_or((0, "-"), |g| (g.time.as_micros(), g.verdict.as_str()));
    let (solids, contacts, census_us, census) = match result {
        Ok(BooleanResult::Body(r)) => {
            let from = Instant::now();
            let reading = door_census::read(&r.body, r.contacts(), tol);
            let time = from.elapsed().as_micros();
            let said = match reading {
                CensusReading::Clean => "ok".to_string(),
                CensusReading::Panicked => "panicked".to_string(),
                CensusReading::Refused { findings, body } => keep(path, &findings, &body),
            };
            (r.body.solids().count(), r.contacts().len(), time, said)
        }
        Ok(BooleanResult::Empty) | Err(_) => (0, 0, 0, "-".to_string()),
    };
    let line = format!(
        "{}\t{op:?}\t{}\t{faces}\t{}\t{gate_us}\t{outcome}\t{verdict}\t{solids}\t{contacts}\t\
         {census_us}\t{census}\n",
        std::thread::current().name().unwrap_or("?"),
        T::NAME,
        door.as_micros(),
    );
    let written = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut file| file.write_all(line.as_bytes()));
    if let Err(e) = written {
        panic!("door-tier3-meter: the sink {path} refused a line: {e}");
    }
}

/// Writes a refused result beside the sink, once per distinct content,
/// and answers the hash that names it.
///
/// # Panics
///
/// As [`record`].
#[allow(clippy::panic)]
fn keep(sink: &str, findings: &[String], body: &str) -> String {
    let findings = door_census::array(findings.iter().map(|f| door_census::quoted(f)));
    let text = format!("{{\"findings\":{findings},\"body\":{body}}}\n");
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    let hash = format!("{:016x}", hasher.finish());
    let dir = std::path::PathBuf::from(format!("{sink}.bodies"));
    let written = std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(dir.join(format!("{hash}.json")), text));
    if let Err(e) = written {
        panic!("door-tier3-meter: {} refused a body: {e}", dir.display());
    }
    hash
}
