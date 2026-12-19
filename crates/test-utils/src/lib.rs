//! Shared test scaffolding for the whole tree — the pieces several
//! suites would otherwise each hand-roll a copy of.
//!
//! Today it holds:
//!
//! - [`census`], the one declared-set-against-witnessed-set
//!   comparison, so a suite whose subject is a list kept in step by
//!   hand does not keep a second copy of the comparator that way too.
//! - [`cone_cut`], a double cone cut by a plane in double-double
//!   arithmetic: the oracle the plane × cone rows in two crates judge a
//!   served line pair, and their fixtures' poses, against.
//! - [`f6`], the ratified `Display` contract's predicate — a refusal
//!   renders as a sentence and never as its own `Debug` dump — with the
//!   variant identifier read off the value rather than written down
//!   beside the assertion. The field punctuation is NOT: it is the
//!   caller's hand-written roster, and [`f6`]'s own module docs argue
//!   why deriving it was tried and refused.
//! - [`kernel_limit`], a fixture pinned to refuse as limb 2's kernel
//!   approximation limit at the tolerance rows it cannot certify at.
//! - [`pinned_red`], a red row pinned to stop where main stops it, at
//!   the ε rows it is red at, while the row that owns its fix is open.
//! - [`pinned_text`], a message pinned by its text, each number it
//!   computes pinned by a range rather than by its printed digits.
//! - [`fuzz`], the harness every randomized falsification sweep draws
//!   its RNG, its per-run seed and its EFFORT dial from.
//! - [`offer`], an offered tolerance executed: the refusal re-raised
//!   in a process of its own just below the value it offered, and the
//!   chain followed until it passes or the offer is shown false.
//! - [`mod@own_thread`] and [`panic_capture`], the two halves of one
//!   capture: the panic MESSAGE an assertion produced, taken from a
//!   panic hook rather than by downcasting the unwind payload, and the
//!   same thing for a subject that has to run on a thread of its own
//!   because a panic leaves process- or thread-state behind it;
//!   [`mod@own_thread`] also names the wasm32 build's stack, the
//!   smallest a door runs on, and runs a subject on it.
//! - [`mod@roster`], the weld between a file's `//!` roster of its own
//!   `#[test]` rows and the rows libtest says the binary holds — one
//!   ident per row, so a retired name is a compile error.
//! - [`refusal`], the shape a refusal the viewer shows must have —
//!   the word budget, and no stage prefix, `Debug` struct or arena key
//!   — read structurally off the rendered sentence.
//! - [`source`], the SHARED Rust lexer for guards that pin a claim
//!   about the code against the code — three views of a file (code
//!   only, code with literals, prose alone) plus the traversals and
//!   balanced-text operations that read them. The readers still
//!   outside it are enumerated in `tests/reader_census.rs`.
//! - [`arc_row`], an arc rim's `IsoArc` row compared against the row it
//!   should be, which two suites in two crates make.
//! - [`seam_census`], the classification of a planar normal against
//!   `Vec3::orthonormal_basis`'s seam, which three corpus instruments
//!   in three crates each need and none of them owns.
//! - [`vacuity`], the **anti-vacuity floor** — a statement of how much a
//!   sampling guard actually exercised, printed every run and asserted,
//!   so a run that exercised nothing goes red instead of green.
//! - [`symbol_id`], a symbolic-tier parameter's id spelled as text, for
//!   a test that names its parameters rather than minting them.
//! - [`tightness`], its companion for a certified bound: the CEILING a
//!   `bound >= truth` row cannot state, measured per site, plus the
//!   check that the ceiling sits below the scale at which the
//!   enclosure has degenerated to the whole object.
//!
//! # DEV-ONLY, by convention
//!
//! Nothing depends on this crate outside `[dev-dependencies]`, and
//! nothing should: a crate that no production manifest names cannot be
//! reached from a production build path.
//!
//! Being a LEAF of the tree — no dependency on any crate of it; its one
//! dependency is the external leaf `libm`, for D9 — is the other half
//! of the point.
//! `interval-transcendentals/` is its own workspace root and is
//! path-depended on by `geom-core` (the interval scalar's backend),
//! so its tests could never have used a harness living in `geom-core`
//! without inverting the layering. Below everything, there is no cycle
//! to create.

#![cfg_attr(not(test), deny(clippy::disallowed_methods))]
pub mod admission;
pub mod arc_row;
pub mod census;
pub mod cone_cut;
pub mod f6;
pub mod fuzz;
pub mod kernel_limit;
pub mod least_eps;
pub mod offer;
pub mod own_thread;
pub mod panic_capture;
pub mod pinned_red;
pub mod pinned_text;
pub mod rates;
pub mod refusal;
pub mod roster;
pub mod seam_census;
pub mod source;
pub mod tightness;
pub mod vacuity;

pub use least_eps::{eps_row, least_eps, the_offer_stands_down};

/// **A test's parameter id, from the text it names the parameter by.**
/// A document mints its variables' ids; a test of the symbolic tier has
/// no document, and naming its parameters `"x"` and `"y"` is what keeps
/// the row readable. One name is one id, so two occurrences spelled
/// alike are one symbol.
///
/// The fold is the one `ParamSymbol::of(name)` used before symbols were
/// keyed by a minted id (a 128-bit FNV over a tag word and the name's
/// bytes, truncated), so every symbolic-tier row keeps the symbol ORDER
/// it was measured under: that tier's reach depends on the order its
/// symbols sort in, and a test fixture is no place to move it.
#[must_use]
pub fn symbol_id(name: &str) -> u64 {
    const OFFSET: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
    const PRIME: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013b;
    let word = |h: u128, w: u64| {
        w.to_le_bytes()
            .iter()
            .fold(h, |h, &b| (h ^ u128::from(b)).wrapping_mul(PRIME))
    };
    let h = name
        .bytes()
        .fold(word(OFFSET, 0x5359_4d5f_5041_5241), |h, b| {
            word(h, u64::from(b))
        });
    let h = if h == 0 { OFFSET } else { h };
    // Truncation is the fold's definition: the low 64 bits.
    #[allow(clippy::cast_possible_truncation)]
    let low = h as u64;
    low
}

/// Declares the source paths a randomized or otherwise expensive suite is
/// SPECIFIC TO, so a pull-request gate can skip it when none of them moved.
///
/// The invocation is read out of the SOURCE TEXT by
/// `scripts/ci-filter.py`, which runs in a job with no toolchain and
/// therefore cannot ask the compiler anything. What the macro itself buys is
/// the half a text scan cannot: a misspelt marker is a compile error rather
/// than a silently ungated suite. It expands to nothing.
///
/// # Where it goes, and what it gates
///
/// One invocation per file, at the top of it.
///
/// * `crates/<c>/tests/<suite>.rs` — gates every test in that suite, which
///   is one `#[path]` module of the crate's aggregated `tests/all.rs`.
/// * `crates/<c>/src/<path>.rs` — gates every test in that file's module,
///   whole-file granularity. A file that also carries production code puts
///   the invocation INSIDE that file's `#[cfg(test)]` module, because this
///   crate is a dev-dependency and does not exist in a production build —
///   and because a bare top-level `#[cfg(test)]` line is what some of this
///   tree's source censuses read as the production/test cut, so a second one
///   makes that cut ambiguous. A file whose whole module is already
///   `#[cfg(test)] mod …` in its parent needs neither.
///
/// # What the paths mean
///
/// Repo-relative, files or directories; a trailing `/` means "anything
/// under". THE FILE CARRYING THE MARKER IS ALWAYS AN IMPLICIT MEMBER, so it
/// is never listed. Every listed path must exist —
/// `scripts/gates/gated-suite-paths.sh` fails the `discipline` row when one
/// does not, which is what stops a rename from turning a gate into "never
/// runs on a pull request".
///
/// ERR TOWARD NAMING MORE. The cost of a path set that is too wide is a run
/// the change did not need; the cost of one that is too narrow is a break
/// that waits for the nightly, which runs the whole gated set ungated. An
/// upstream file whose change would plausibly break the suite belongs in the
/// set even when the suite does not name it.
#[macro_export]
macro_rules! gated_to {
    ($($path:literal),+ $(,)?) => {};
}
