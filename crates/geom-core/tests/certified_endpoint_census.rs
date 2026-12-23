//! **The endpoint-read census: every production read of one side of a
//! certification bracket, counted and dispositioned.**
//!
//! # Why this row exists
//!
//! A certification bracket's refusal is its DECORATION (`dec < Def`,
//! asked as `!Interval::is_certified()`), not a NaN pair: a quotient by a
//! divisor not proven away from zero, a negative integer power, and a
//! crossing from a scalar that may not certify all carry **ordinary
//! endpoints**. A consumer that reads one endpoint and compares it
//! therefore takes the certifying branch on a value that does not
//! certify, unless the site asks [`geom_core::Interval::is_certified`] by
//! name — and `Real::is_poison`, which at the interval scalar asks only
//! NaI or empty, is not that question.
//!
//! This row is the sweep, executed: it walks the certification code by
//! one rule and pins, per file, how many production endpoint reads it
//! holds and how many of those sit in a function that asks the
//! refusal. **A read added anywhere in that code moves a number here**,
//! so it cannot land without being dispositioned.
//!
//! # What the two numbers mean
//!
//! * `reads` — production `.lo()` and `.hi()` call sites in a file of
//!   the population below ([`endpoint_reads`]). It is a SITE count, read
//!   off the file's text rather than its lines: two reads on one line
//!   are two, and a read rustfmt reflows onto another line is the same
//!   read, so a formatting change moves nothing
//!   ([`a_reflowed_read_moves_no_count`]).
//! * `asking` — of those, the reads whose innermost enclosing `fn` item
//!   ([`fn_items`], from the keyword to the close of its body) mentions
//!   `is_certified()` anywhere. The refusal being IN the function is what
//!   this can see; that it guards THIS read is the reader's judgement,
//!   at the site.
//!
//! The remainder — `reads − asking` — is dispositioned by hand, and the
//! disposition is named per file in [`ROSTER`] below.
//!
//! # The population
//!
//! Two parts, walked as one:
//!
//! * every `crates/*/src` file whose PRODUCTION code reaches the
//!   certification arithmetic ([`reaches_certification`]): it names the
//!   `geom_core::interval::certification` module — the only route to the
//!   [`Certification`](geom_core::interval::certification::Certification)
//!   doors, which are that trait's and are listed there, not here — or it
//!   crosses into certification (`Interval::from_certified`) or refuses a
//!   bracket (`.is_certified()`). The key is what the code does, read off
//!   the same CODE view the counts are, so a file enters when it starts
//!   building or refusing certification brackets and leaves only when it
//!   stops — never because a comment moved. The module half of the key
//!   is `scripts/gates/certification-doors.sh`'s key, and
//!   [`the_door_importers_are_the_gate_s_allowlist`] holds the two
//!   instruments to one population;
//! * every file in [`HOLDERS`]: the files that hold certification
//!   brackets, by name, whether or not they call a door. A file that
//!   reads a bracket it was handed calls no door, and the door key alone
//!   cannot see it.
//!
//! # Blind spots, stated
//!
//! 1. **Type-blind.** It cannot tell a certification endpoint from a
//!    `Bounds::lo()` on an evaluation scalar, so `ssi/certify.rs`'s
//!    `T: Bounds` reads are counted here and are not this census's
//!    subject at all — `Bounds` is decoration-blind by ratification.
//!    They are in the remainder, named below.
//! 2. **Function-scoped.** A refusal anywhere in the innermost enclosing
//!    `fn` item counts, including one that guards a different value; a
//!    closure is not an item, so a read in one is its function's.
//!    Narrowing it to "before this line" would mis-read the sites that
//!    bind an endpoint and refuse on the next line, which is the
//!    ordinary spelling here.
//! 3. **A certification endpoint handed to a helper taking `f64`** is no
//!    longer an enclosure where the comparison happens, and no text scan
//!    can follow it.
//! 4. **Macros are read as text, not expanded.** A read in a macro
//!    invocation's arguments is counted where it is written; a read in a
//!    `macro_rules!` body is counted once, at the definition, attributed
//!    to whatever item encloses the definition (none, at module level,
//!    so not asking); and no read is attributed per expansion, so a
//!    macro that expands a read into ten functions counts it once.
//! 5. The production/test cut is the GATE'S, `scripts/gates/lib.sh`'s,
//!    so the two instruments cannot disagree on which files are
//!    importers: a file a test-only `mod x;` mounts is dropped whole
//!    ([`test_only_mounts`], rustc's placement, `#[path]` and inline
//!    modules included), and inside a file every item under a test-only
//!    `cfg` — a module, a function, a `use`, an `impl` — is dropped line
//!    for line as the gate's reader drops it ([`production`]), which
//!    shares that reader's one-line blind spot (a production item on the
//!    same line as a test-only one's close is dropped with it; rustfmt
//!    never writes one). The key is read per STATEMENT, as the gate
//!    reads it ([`statements`]). It all runs over `test_utils::source`'s
//!    CODE view — comments and string literals blanked, newlines kept —
//!    so every brace and `;` it counts is a real one, and this row rolls
//!    no lexer of its own (`crates/test-utils/tests/reader_census.rs`).
//! 6. **A new holder is invisible until it is listed.** A file that
//!    comes to hold a certification bracket without calling a door, and
//!    is not in [`HOLDERS`], is outside the population: a read there
//!    happens and nothing here counts it. No text key can find such a
//!    file, because the bracket's type is also the evaluation scalar —
//!    telling the two apart needs name resolution, a compiler, not a
//!    lexer. The module key is textual too, but it is the one route to
//!    the doors: the trait is sealed, reached only through its module,
//!    and re-exported nowhere — the gate's REEXPORT reds a `pub … use`
//!    of it in any production file — so a door call cannot be written
//!    without the module's name somewhere in the file. The routes the
//!    gate states it cannot see (its KNOWN GAPs 4 and 5: a public
//!    subtrait, a macro-written path) this census cannot see either.
//! 7. **A read spelled as a path** — `Bounds::lo(x)`, or `Bounds::lo`
//!    handed on as a function — carries no `.lo()` and is not counted.
//!    The production ones in the population are `Bounds` reads on the
//!    evaluation scalar (`ssi/certify.rs`'s `certify_branch`, the tube
//!    ladder's widest rung; `edge_nurbs.rs`'s per-sample lever, a
//!    refusal's payload) or the type's own body (`interval.rs`'s
//!    `from_certified` and span locator).
//! 8. **A const-generic argument written with braces** (`Foo<{ N + 1 }>`)
//!    in a signature is read as the item's body: the walk's terminator
//!    ([`source::item_body`]) treats `<` as no bracket, so the `{` of
//!    `{ N + 1 }` opens a "body" that is balanced and closes at once.
//!    Nothing reds — no item is unterminated — and the true body that
//!    follows is no item's, so its reads fall to the ENCLOSING item: at
//!    module level that is none, a false "not asking"; but inside an
//!    outer `fn` that asks `is_certified()`, it is a false "asks", the
//!    unsafe direction, and silent. No production item in the population
//!    is spelled so today.
//!
//! # Where it lives, and why here
//!
//! In `geom-core/tests/` rather than beside the consumers, because the
//! subject is one type's doors across six crates and no consumer crate
//! can see the others. `geom-core` owns the type.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use test_utils::source;

// Every crate the population walks — it reads every `crates/*/src` —
// and the gate whose allowlist the cross-read row reads; held to the
// walk by `the_suite_is_gated_to_every_crate_it_walks`.
test_utils::gated_to![
    "crates/bvh/src/",
    "crates/dev-externals/src/",
    "crates/editor-core/src/",
    "crates/geom/src/",
    "crates/geom-brep/src/",
    "crates/geom-core/src/",
    "crates/mesh/src/",
    "crates/pncad/src/",
    "crates/pncad-py/src/",
    "crates/profile/src/",
    "crates/quantity/src/",
    "crates/scalar-map-derive/src/",
    "crates/source-scope/src/",
    "crates/speed-reference/src/",
    "crates/step-export/src/",
    "crates/step-import/src/",
    "crates/stl/src/",
    "crates/sweep/src/",
    "crates/test-utils/src/",
    "crates/topo/src/",
    "crates/verbs/src/",
    "crates/viewer/src/",
    "scripts/gates/certification-doors.sh",
];

/// The inherent doors whose call puts a file in the population besides
/// the module key: the crossing into certification arithmetic and the
/// predicate that refuses a bracket, as they are spelled at a call site
/// in the CODE view. The trait's doors need no entry: a file cannot call
/// one without naming the module ([`names_the_certification_module`]).
const INHERENT_DOORS: &[&str] = &["Interval::from_certified(", ".is_certified()"];

/// The trait's home: it defines the doors rather than importing them.
const TRAIT_HOME: &str = "crates/geom-core/src/interval/certification.rs";

/// The gate that holds the importers, whose allowlist
/// [`the_door_importers_are_the_gate_s_allowlist`] reads.
const GATE: &str = "scripts/gates/certification-doors.sh";

/// Whether a CODE-view statement names the certification module as a
/// path — `certification::`, or `certification as` followed by
/// whitespace, at an identifier boundary, with any whitespace between
/// the word and what follows it. The gate's `CERT_KEY_RE`, over the
/// same statement it reads ([`statements`]). The bare word is also a
/// struct field elsewhere in the tree (`certification: …`), which is why
/// the key is the path and not the word.
fn names_the_certification_module(statement: &str) -> bool {
    let mut rest = statement;
    while let Some(at) = rest.find("certification") {
        let after = rest[at + "certification".len()..].trim_start();
        if source::boundary_before(rest, at)
            && (after.starts_with("::")
                || after
                    .strip_prefix("as")
                    .and_then(|a| a.chars().next())
                    .is_some_and(char::is_whitespace))
        {
            return true;
        }
        rest = &rest[at + "certification".len()..];
    }
    false
}

/// A file's production lines as `lib.sh`'s STATEMENT view has them: cut
/// at every `{`, `}` and `;`, each run of whitespace (newlines included)
/// one space. This is the view the gate keys on, so a path split across
/// lines — `certification` on one, `::Certification` on the next — is
/// one statement to both instruments rather than a key the gate reads
/// and this row does not.
fn statements(lines: &[String]) -> Vec<String> {
    lines
        .join("\n")
        .split(['{', '}', ';'])
        .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|s| !s.is_empty())
        .collect()
}

/// Whether a file's production statements reach certification
/// arithmetic: the module key, or an inherent door.
fn reaches_certification(lines: &[String]) -> bool {
    // Every needle below holds one of these identifiers whole, and no
    // identifier is split across lines, so a file without one cannot
    // match and is not joined into statements at all.
    if !lines
        .iter()
        .any(|l| l.contains("certification") || l.contains("_certified"))
    {
        return false;
    }
    statements(lines).iter().any(|s| {
        names_the_certification_module(s) || INHERENT_DOORS.iter().any(|door| s.contains(door))
    })
}

/// The files that hold certification brackets, walked whether or not
/// their production code calls a door: every `crates/*/src` file that
/// named the certification type when it was a type of its own, plus the
/// two that read its brackets without naming it (the SSI driver's
/// pcurve windows, and the scalar the crossing starts from).
///
/// **A fixed list, not a rule**, and the choice is forced (blind spot 6):
/// deciding whether a file holds certification brackets needs name
/// resolution. What keeps it honest is that each entry's counts are
/// pinned in [`ROSTER`] like every other file's, so a read arriving in
/// one of them reds, and [`every_listed_holder_exists`] reds when an
/// entry names a file that is gone — a list that silently shrinks is
/// the failure a list invites. An entry ending `/` lists a directory,
/// every file under it ([`held`]): the quadrature's lanes, one module
/// split by file.
const HOLDERS: &[&str] = &[
    "crates/geom-brep/src/offset_fit.rs",
    "crates/geom-brep/src/offset_meters.rs",
    "crates/geom-brep/src/pair_section/spline_implicit.rs",
    "crates/geom-brep/src/patch_bound.rs",
    "crates/geom-brep/src/pcurve_cache/patch.rs",
    "crates/geom-brep/src/props/mod.rs",
    "crates/geom-brep/src/props/quad/",
    "crates/geom-brep/src/ssi.rs",
    "crates/geom-brep/src/ssi/certify.rs",
    "crates/geom-brep/src/ssi/enclose.rs",
    "crates/geom-brep/src/ssi/exhaust.rs",
    "crates/geom-brep/src/ssi/implicit_chart.rs",
    "crates/geom-core/src/interval.rs",
    "crates/geom-core/src/lib.rs",
    "crates/geom-core/src/real.rs",
    "crates/geom-core/src/spline/algebra.rs",
    "crates/geom-core/src/spline/compose.rs",
    "crates/geom-core/src/spline/compose/patch.rs",
    "crates/geom-core/src/spline/compose/tensor.rs",
    "crates/geom-core/src/spline/hull.rs",
    "crates/geom-core/src/spline/net.rs",
    "crates/geom-core/src/sym/read.rs",
    "crates/geom-core/src/sym/signed.rs",
    "crates/geom/src/curves/nurbs.rs",
    "crates/geom/src/curves/second_derivative.rs",
    "crates/geom/src/net.rs",
    "crates/geom/src/surfaces/nurbs.rs",
    "crates/mesh/src/nurbs_cert.rs",
    "crates/step-import/src/recognize_curve.rs",
    "crates/topo/src/injective/one_run.rs",
    "crates/topo/src/props/quad_lane.rs",
];

/// Whether `rel` is one of [`HOLDERS`]: a listed file, or a file under a
/// listed directory (an entry ending `/`), so a file added to a listed
/// directory is walked without a line here.
fn held(rel: &str) -> bool {
    HOLDERS.iter().any(|h| {
        if h.ends_with('/') {
            rel.starts_with(h)
        } else {
            rel == *h
        }
    })
}

/// One entry per file walked with at least one endpoint read — every
/// `crates/*/src` file whose production code reaches certification
/// arithmetic ([`reaches_certification`]), and every file in [`HOLDERS`]:
/// the path, the production endpoint reads, and how many of those sit in
/// a function that asks `is_certified()`.
///
/// The remainder is dispositioned here, one note per file that has one.
/// Nothing checks these notes — they are prose beside a number the walk
/// re-derives, exactly like the ratification citations on
/// `bounds-allowlist.sh`'s file list, and they are here so a reader who
/// reds this row learns what the numbers were for.
const ROSTER: &[(&str, usize, usize, &str)] = &[
    (
        "crates/geom-brep/src/carrier_net.rs",
        4,
        0,
        "all 4 are `outer_ends`' reads, `T: Bounds` reads of an edge interval's evaluation \
         bracket (blind spot 1), not a certification bracket: the interval's outer ends, the one \
         spelling of that rule, and it branches on nothing. Its callers are `carrier_span` (the \
         closed-form certificate span and the general image's schedule), the fitted row's \
         coverage gate and the analytic rung-3 tube's piece, each behind a check 2 that has \
         decided `t1 - t0` through `decide` and so refused an uncertified parameter; a NaN end \
         that reached the fitted gate fails it, and `chart_image`'s domain door refuses one in a \
         span",
    ),
    (
        "crates/geom-brep/src/curve_face/spline_face.rs",
        44,
        41,
        "41 sit in a function that refuses by name: `certified_window`, the NURBS \
         carrier's window over a parameter enclosure, the sector reading (`sector`, 19), the cut \
         and speed bounds (`cuts`, `speeds`), the Krawczyk step (`krawczyk_with`), `isolate`, \
         and `window_harmonics` (6): a conic's window over `t`, built only where `t` certifies, \
         and each axis's harmonic rebuilt from two ends that each certify. The remainder: \
         `MeetingBox::length`'s 1, the upper end of a meeting's box along the carrier \
         (`speed · width`, exact points off a certified isolation), handed to `decide_admit` as \
         the check's reach; it branches on nothing, and the door refuses a reach that is not \
         finite (`Unadmitted::Unbounded`). `end_state`'s 2, the middle of each of the \
         projection run's brackets, a seed: the foot it stops at is only where the end's \
         state is evaluated, at that exact point (`self.at`), and decides nothing itself",
    ),
    (
        "crates/geom-brep/src/intersect/section_bounds.rs",
        24,
        24,
        "",
    ),
    (
        "crates/geom-brep/src/krawczyk.rs",
        6,
        4,
        "the remainder is `midpoint`'s 2, which `midpoints` reads row by row: the real matrix \
         whose inverse `Y` preconditions the operator, and any `Y` keeps the test sound, so a \
         midpoint read off an enclosure that does not certify can cost a proof and never make \
         one, and `image` itself refuses an image that does not certify",
    ),
    (
        "crates/geom-brep/src/offset_fit.rs",
        12,
        10,
        "nine reads are in `cell_terms`, which refuses to `None` by name, and one is \
         `e_floors`' box mignitude, read after it asks `is_certified()`. The remainder is \
         `e_low_witness`'s 2, the `e_low` that `cell_bound` hands `cell_terms`: its only \
         production call is there, after both `e_floors` intervals have asked `is_certified()`",
    ),
    (
        "crates/geom-brep/src/offset_meters.rs",
        25,
        16,
        "the mignitude, the curvature join and `cell_distance` refuse by name: a cell whose \
         partial does not certify is read at distance `0`, the vacuous lower bound. The \
         remainder is eight ends of `Ends` in `arm_question_is_poison` (2) and `arm_outward` \
         (6): only a scalar makes an `Ends`, and only of a value that certifies, so the \
         refusal was asked where each was made. NOT DISPOSITIONED: `crease_points`'s 1 \
         (BOXFINISH's PR 9843), a crease knot's low end read as the point it is (GREEN, \
         `work/green/main-red-the-endpoint-census-reads-injective-at-477-and-197-against-471-and-193`)",
    ),
    (
        "crates/geom-brep/src/pair_section.rs",
        6,
        6,
        "`farthest`'s 4, each side read only once both `is_certified()`, else `NaN`; and \
         `TubeRun::of`'s 2, a side's ends read through `is_certified().then`, so a piece with a \
         side that does not certify has no run",
    ),
    (
        "crates/geom-brep/src/pair_section/ruling.rs",
        17,
        17,
        "all seventeen are `coverage`'s, the debug-only cross-check of the sweep's count. \
         Eight read a root by both its forms where both divisors stand off zero: `flat`'s 4, \
         each form's hull rebuilt as two points to meet them, the hull of a quotient by a \
         divisor `apart` certified off zero, of sums, products and roots clipped at zero, so \
         it certifies; and the debug assertion's 4, comparing the two, behind \
         `is_certified()`. The other nine: `clear`'s \
         gap (2) and `Δ`'s high end (1), each behind its own `is_certified()`; `apart`'s two, \
         behind its own `is_certified()`; and the unseparated root's four (`|−B + σ√D|`'s low \
         end, `|A|`'s high, the ball's reach and the ruling's speed), not behind an ask, each \
         the end of an enclosure that bounds the way it is read, formed by sums, products and \
         roots alone. The two sign tests (`Δ < 0`, `apart`'s off-zero) stay off the funnel: \
         each is a certified exclusion of zero, `Δ`'s proving a ruling misses the partner and \
         `apart`'s the divisor of the root's quotient, a proof the walk states and not a \
         decision at the band, and a band only makes them refuse more; `decide` would also \
         record, from a walk only debug builds run, a decision release builds never make",
    ),
    (
        "crates/geom-brep/src/pair_section/spline_implicit.rs",
        3,
        1,
        "the 1 that asks is `ray_at`'s lead, read where it certifies. The other 2 read \
         the pivot's lift, the foot's height over the stored plane divided by the stored \
         normal's length: `Pivot::shift`'s upper end, which pads the reading's band, and a \
         quotient by a length not proven away from zero has an end that is not finite, which \
         `band.padded` refuses (`SectionError::Unaccounted`) before any reading exists; and \
         `Bracketed::at`'s, the same lift carried on the reading's form, which is only the \
         bracket's first step, every side it keeps decided by `Bracketed::sign`, which asks \
         `is_certified()` (`ssi::section::sign`), its pad the reach over the span it kept",
    ),
    (
        "crates/geom-brep/src/pair_section/spline_implicit/cells.rs",
        20,
        20,
        "",
    ),
    (
        "crates/geom-brep/src/pair_section/spline_implicit/curved.rs",
        3,
        3,
        "",
    ),
    (
        "crates/geom-brep/src/pair_section/spline_implicit/sweep/critical.rs",
        15,
        2,
        "the 2 that ask are `node_frame`'s width, read only where all three of `S(b)`'s \
         coordinates certify and NaN otherwise, which the listing refuses (`NODE_BOX`). Of the \
         other 13, `decide`'s 4 and `region`'s 8 read the ends of `last`, the box \
         `ssi::node::isolate` contracted to, and of the squares `region` tries: `last` is \
         `range` of the ends of the box read (two `f64` pairs) met with a Krawczyk image that \
         `krawczyk_split` asks `is_certified()` before it meets them, so its ends are a \
         certified bracket's; a square is `range` of two `f64` ends, its half-width only \
         bounded below by `last`'s, and each square kept is proved again by `krawczyk`. \
         `along_line`'s 1, its norm, is minted a fresh point, but the slope's numerator \
         carries the gradient's and the direction's decoration, which its caller asks \
         (`slope.is_certified()`)",
    ),
    ("crates/geom-brep/src/pair_section/winds.rs", 12, 12, ""),
    (
        "crates/geom-brep/src/patch_bound.rs",
        16,
        6,
        "six ask: the rational arm's two quotient readings, each guarded by the `is_certified()` \
         this counts (`certified_sup` reads `hi` and `certified_inf` reads `lo` only after asking \
         by name), and the ball algebra's four (`Ball::dot`'s and `Ball::cross`'s reach, \
         `Ball::norm_sq`'s two ends), each read after both balls ask `Ball::is_certified`. The \
         remainder is `centre`'s 2, safe because a centre is a translation choice and \
         no enclosure rests on it: it takes midpoints, contributes `0` for a non-finite one and \
         answers `0` for a non-finite mean, so a refused input still yields a finite centre and \
         the reach about it reports the trouble. NOT DISPOSITIONED: BOXFINISH's PR 9843's 8, \
         `quotient_weights`' 3 (a weight read as one real where its ends meet, else NaN, \
         which the regime refuses) and `quotient_cells_where`'s 5 (the window's frame point, \
         its ends or their midpoint) (GREEN, \
         `work/green/main-red-the-endpoint-census-reads-injective-at-477-and-197-against-471-and-193`)",
    ),
    ("crates/geom-brep/src/patch_carrier.rs", 2, 2, ""),
    (
        "crates/geom-brep/src/pcurve_cache.rs",
        9,
        2,
        "`certified_lower`/`certified_upper`'s 2 read only after asking by name. The remainder is \
         5 schedule reads and 2 basis selections. `Parts::of`'s 3 are `ByTurn`'s count of a span's parts: its controls' \
         extent from their brackets' ends and their least axis distance's `lo`, compared to cut \
         the span finer. A refused bracket only moves the count (a NaN compares false and cuts \
         finer, up to the most), and each part's hull bounds `|f|` at any count through the \
         asking reads. `Limb2Net::of`'s 2 are its spindle `mid`: the squared distance of a window end from \
         the axis, read at its bracket midpoint only to choose whether that end's grid is graded \
         toward the apex (`apex_grading`). The grid is only breaks of the carrier's enclosing net, \
         which encloses over any breaks, and every span hull of it reads its ends through the \
         two asking reads above; so a refused bracket moves where the net is cut, never what a \
         span certifies, and a NaN reading compares false and grades nothing. `limb2_twin`'s 2 \
         are the midpoint of each component of the squared axis, read only to pick the \
         coordinate axis least along it as the reference (a selection of a basis, no \
         decision): the reference's part square to the axis is formed in the scalar and the \
         frame squared about it there, so the reading picks which basis, never what the frame \
         holds; a NaN reading compares false and picks `z`",
    ),
    (
        "crates/geom-brep/src/pcurve_cache/patch.rs",
        2,
        0,
        "both are the enclosing patch's `mag`, a chart radius's magnitude read only to choose how \
         many pieces an angle's window is cut into and at what degree. Every control is formed \
         in interval arithmetic from the chart's own brackets, so a refused one's decoration \
         rides into the controls and the composite that reads them; a refused bracket moves \
         where the window is cut, never what a control encloses, and a NaN magnitude \
         refuses as no size (`PatchRefusal::NoWidth`)",
    ),
    ("crates/geom-brep/src/pcurve_cache/projected.rs", 3, 3, ""),
    (
        "crates/geom-brep/src/pcurve_cache/speed.rs",
        52,
        13,
        "not yet dispositioned: `net_stretches` and `hull_levers` ask `is_certified()` of \
         every bound they read; the 39 that do not ask are \
         `work/tesslane/the-chart-speed-bounds-endpoint-reads-are-undispositioned`",
    ),
    ("crates/geom-brep/src/props/bracket.rs", 9, 9, ""),
    (
        "crates/geom-brep/src/props/quad/cells.rs",
        5,
        4,
        "`ratio_hull`'s 4 refuse the bracket they read by name. The remainder is \
         `MeasureCells::build`'s 1, `origin`, a frame choice: the measure quotients' `N = \
         A·(A_u×A_v) + c·M̃` holds for every frame `c`, so no enclosure rests on which point it \
         is",
    ),
    (
        "crates/geom-brep/src/props/quad/net.rs",
        7,
        2,
        "`widen`'s 2 refuse the bracket it reads by name. The remainder is the 5 weight reads, \
         `PatchNet::at`'s 1, `is_rational`'s 1, `weights_positive`'s 1 and \
         `weights_constant_along_v`'s 2 (which `weights_constant_along_u` reads through \
         `transposed`, a copy of the same channel). Each reads the weight channel that \
         `PatchNet::new`, its one constructor, fills with `pt` of a weight it has checked finite: a \
         point bracket that certifies, whose `lo` IS the weight (`with_weights`)",
    ),
    (
        "crates/geom-brep/src/props/quad/projected_edge.rs",
        5,
        5,
        "",
    ),
    (
        "crates/geom-brep/src/props/quad/rotational.rs",
        22,
        19,
        "19 read after asking by name. `rotational_cut_face_rounds`' 2 are the ring torus's \
         floor, `(R − r).lo()` and `r.lo()`; `torus_face`'s 14 are its count window, every one past a refusal \
         unless `x` and `A` both certify with `A.lo() > 0`, so `x + n·A` at the finite count `n` \
         certifies too. The remainder is `piece_reach`'s 1, the chart radius's \
         upper end scaled to the length a rational chart term's round-0 piece may span: a \
         schedule (`term_schedule`, whose pieces each ask their own speed's `is_certified()`, \
         feeding the rounds' cost), so a refused radius moves how finely the term is first cut, \
         never what a piece certifies; and `RoundZero::same`'s 2, the bits of a chart radius \
         compared only inside `projected_at`'s assertion that the entry read round 0's terms for \
         the integrand asked, so they decide a panic, never an enclosure",
    ),
    (
        "crates/geom-brep/src/props/quad/trimmed.rs",
        9,
        3,
        "`norm_lo` (1) and `cuts`' crossing bracket (2) refuse the bracket they read by name. The \
         remainder is `composite_piece`'s 3: the located cell's containment test only picks \
         which cell's polynomial the rule reads, and the rule then integrates at `chord.ell` of \
         the same chord, whose slope's decoration rides into the piece's value (an uncertified \
         slope makes an uncertified piece, and `widen` hands one on unwidened); the column \
         bound's `h` is the width of a hull `ParamRange::certified` has just accepted, a \
         difference of two finite point brackets; and `Quotient::of`'s 3, the trim box's ends \
         clamped to the chart's domain to place the hull blocks the quotient's area reads. Each \
         block is read over its own cell, and a region the blocks do not cover reads refused \
         (`QuotientBlocks::area_over`), so a refused box moves coverage, never what a block \
         encloses. The area's own ends, which `area_settled`, `lever_met` and `lever_in_reach` \
         read to choose what to read next, go through `lo_or_refuse` and `certified_hi`, so an \
         area that does not certify is `NaN` and no choice holds of it. Every other read in \
         `props/quad/` goes through \
         `lo_or_refuse`/`certified_hi`/`mid` (`props/bracket.rs`), which are the guarded ones, \
         or asks `is_certified()` of the bracket it reads (`rotational.rs`)",
    ),
    ("crates/geom-brep/src/props/spiric.rs", 20, 20, ""),
    (
        "crates/geom-brep/src/props/taylor.rs",
        16,
        13,
        "the remaining 3 are safe by construction. `trig_range`'s 2, its half-width, read `pt` \
         differences of two f64 ends the function has checked finite and ordered, so no operand \
         can be refused. `rate_bound_over`'s 1, its sum, reads the `hi` of a product of point \
         brackets: `q − p` of two finite nodes, and the rate the caller's own `f64` upper bound, \
         `NaN` where it reads none, which the sum carries. `primitive_each`'s 1 is counted \
         asking, but its `is_certified()` is `start`'s: the read is a piece's length `h`, the \
         `hi` of `q − p`. A node is `NaN` where `b − a` overflows, and then `pt` of it is NaI, \
         so `total` refuses; `h` scales only `removable`, the width a later round removes, \
         whose `NaN` makes `Run::stop`'s floor comparison false. Every other read sits in a function \
         that refuses a refused input by name (`composite_by`, 10; `trig_of`, 2), and the \
         integrands' trig jets read through `trig_of` (`trig_jets`)",
    ),
    (
        "crates/geom-brep/src/props/trig.rs",
        2,
        0,
        "the two half-angle clamps (`trig_over` and `spread_cos`, 1 each) build from `pt` of a \
         finite f64 with nonzero exact divisors, so no operand can leave a domain (argued at \
         each)",
    ),
    (
        "crates/geom-brep/src/ssi.rs",
        12,
        0,
        "all 12 are the two march contexts' slab corners (`march_seeds` and `idealized_trace_r3`, \
         6 each), safe by construction: `SsiDomain::slab` is `Box3::around` of a `Point3<f64>` \
         and an `f64` half-extent, and an `f64`'s refusal IS its NaN — the crossing has no \
         decoration channel to carry a refusal in, so a refused slab reads NaN at both ends",
    ),
    (
        "crates/geom-brep/src/ssi/boundary.rs",
        1,
        0,
        "the one is `sine`'s upper end of the speed times the gradient's supremum, two finite \
         positive points (both refused to `0.0` otherwise), so the product certifies, and the \
         quotient rounds down: a lower bound on the sine",
    ),
    (
        "crates/geom-brep/src/ssi/certify.rs",
        38,
        10,
        "The 10 that ask are the chart tube's span-hull window (`span_hulls` refuses \
         either window hull by name before padding it — a refused hull is NaI, and its NaN ends \
         name no window), and `cube_ends`' 6: `far`'s 4, a box's reach of the carrier's end, \
         which only select an apex or a link to try, each cube then held to \
         `contained_in` and claimed by `apex_alone` or the crossing's own reading; and the \
         apex's value on the partner (2), read behind its own `is_certified()`. Of the other 28, `NodeCubes::pad`'s 4 select a link's pad, the \
         middle of the node's point and the gap of the link's hull from it: the limbs are read \
         over the padded box itself, so any pad is sound and a gap read wrong only narrows or \
         widens the tube. 16 are `T: Bounds` reads on the evaluation scalar and not \
         certification endpoints at all — blind spot 1: `nurbs_limbs`' 3 are its projection \
         seeds, limb 1's at each sample and the image-miss tell's at a refusing break, a \
         parameter the foot search starts from (structure; the carried distance stays honest \
         whatever the seed), `probe_tube_chart`'s 3 are its reads of the pcurve's tangent, which \
         select a direction (structure, not a bound) and whose norm the probe refuses unless \
         positive finite, and `probe_tube_analytic`'s 2 are its midpoint of the box chain's axis \
         at each end, which selects the axis the end's slice is cut across (structure), \
         `probe_tube_pair`'s 8 are its reads of the two pcurves, their tangents (a direction the \
         probe refuses unless positive finite) and their end states (where an end's slice is \
         cut, structure). `tube_transversality`'s 4 read the ends of the \
         `Clearance` it decides, and every `Clearance` holds a certified enclosure where it is \
         built: `tube_margin` refuses an uncertified one by name, `Clearance::least` folds two \
         into the ordered pair of their ends, `chart_transverse_margin` divides one by a \
         denominator whose lower bound it proved positive (or widens it to an end at `±∞`, a \
         valid half-unbounded or entire bracket), and the chain's seed is `[f64::MAX, +∞]`. \
         `hull_limb`'s 1 is the upper end of the hull's sup plus the knot-rectangle reach, two \
         exact points summed and rounded outward: an upper bound on the limb, decided at the \
         band, where a NaN reads `Indeterminate`. `escape_meter`'s 3 meter an image's \
         escape past its chart's rectangle: the upper ends of the chart's `stretch_sup` arms \
         (certified upper bounds at `Interval`, poison where the statement refuses), and the \
         upper end of their sum of products with the escape, exact points rounded outward, an \
         upper bound on how far the extension's point lies from the chart's. That bound is the \
         reach decided at the band and added to the hull bound; a refused arm makes it NaN, \
         which `clears` does not clear and the band reads `Indeterminate`",
    ),
    (
        "crates/geom-brep/src/ssi/crossing.rs",
        21,
        19,
        "the 19 that ask are the crossing tangency's Krawczyk step (`krawczyk`, 8), the \
         multiplier's divisor (`multiplier`, 1) and the cube's reads (`tangency_in`, 10), each \
         behind its own `is_certified()`. `isolate`'s 2 compare the widths of a box and the \
         next one `krawczyk` hands it, which it hands over only certified: they only choose \
         whether to read again",
    ),
    (
        "crates/geom-brep/src/ssi/enclose.rs",
        61,
        42,
        "`Box3`'s disjointness, containment, centre, split, reach meet and intersection all \
         refuse by name, and so do a cone's apex standing alone (`apex_alone`, 3), the mignitude (`zero_free_lower_bound`, 4), `a_positive` \
         and the cone's gate (`Elevation::gate`, 3: `h`'s sign and `ρ²`'s floor, each read \
         only after its enclosure is certified, a box it cannot decide refused), `tube_margin` \
         (2), `norm_inf` (1) and `seated_at` (2), whose key for a frame it keeps holds each \
         enclosure's certification beside its ends. Of the 19 that do not ask, `Seat::at`'s 2, \
         `Seat::on`'s 2 and `frame_at`'s 2 are midpoints that choose a frame's directions, \
         where any frame is sound, and the axes built on them carry their own enclosures' \
         refusals; `along_at_corners`' 2 choose whether a slope is read again, after \
         `excludes_zero` has asked, and every reading is met through `meet_sound`; `chart_transverse_margin` reads 3: \
         the upper end of the stretch times the gradient's supremum, two finite positive points \
         (each refused otherwise above it), so the product certifies; the lower end of the \
         stretch's infimum times `norm_inf`'s, two points, so the product refuses only on a \
         `NaN` or infinite operand, whose `NaN` lower end fails the `> 0` that admits it as a \
         denominator; and a `Clearance::Clear`'s near end, certified by `tube_margin` just \
         above, over that upper end rounded down: a lower bound. `Clearance::clear`'s 2 and \
         `Clearance::least`'s 6 read the ends of a `Clearance`, whose enclosure is certified \
         wherever one is built (argued at `ssi/certify.rs`'s note); `least`'s straddle `reach` \
         only selects which of two sound straddles it keeps",
    ),
    ("crates/geom-brep/src/ssi/exhaust.rs", 2, 2, ""),
    (
        "crates/geom-brep/src/ssi/four.rs",
        7,
        4,
        "the 4 that ask are `image`'s, the Krawczyk image's preconditioner midpoint and image \
         reads, which refuse a piece unless every image row is certified; its containment and \
         miss tests compare the image's certified sides. Of the 3 that do not ask, \
         `mean_value_excludes`' 2 are its column midpoints, which select an exclusion direction: \
         any fixed direction is sound, and the form built along it is read only through `sign`, \
         which refuses an uncertified enclosure by name. `row_cover`'s 1 reads the graph \
         margin's sign only after `tube_margin` has answered `Some`, which it does only for a \
         margin that certifies",
    ),
    (
        "crates/geom-brep/src/ssi/implicit_chart.rs",
        2,
        0,
        "both are `pass_key`'s, the partner's lift rendered into the key a boundary pass is \
         carried over by. They are an identity, not a bound: `{:e}` renders each end exactly, \
         nothing compares them or takes a branch on them, and a pass carries only between \
         sections whose keys are equal",
    ),
    // pinned red: work/sectarms/six-endpoint-reads-6897-moved-into-node-and-critical-are-unargued.md
    // (`hessian_over`'s two reads here stand without an argument).
    (
        "crates/geom-brep/src/ssi/node.rs",
        28,
        14,
        "the 14 that ask are `krawczyk_split`'s 8 and `read_point`'s 2, the node's Krawczyk \
         test and its critical-value door, moved here from `sweep/critical.rs` by PR 6897, and \
         `jet`'s 4, the closed rectangle the wall's jet is read over, read only once both its \
         sides ask `is_certified()`. Of the other 14, `isolate_split`'s 8 compare the widths \
         of a box and the next one `krawczyk_split` returns, which only choose whether to read again: each is `range` of \
         two `f64` ends or the meet of a box with an image `krawczyk_split` asks \
         `is_certified()` before it meets them; `read`'s 2 are the value's ceiling in metres, \
         which that door decides only after it asks `at.value.is_certified()`; `mid`'s 2 are \
         the Krawczyk box's centre, a seed. UNARGUED: `hessian_over`'s 2, the ends of \
         `x`'s parts its grid reads",
    ),
    (
        "crates/geom-brep/src/ssi/one_arc.rs",
        71,
        26,
        "the 26 that ask: `image_with`'s 6, the Krawczyk image's centre and preconditioner \
         reads, which refuse a piece unless its sides, its Jacobian and both image rows are \
         certified; `farthest`'s 5 and `nearest`'s 5, which refuse a box with any uncertified \
         side by name before reading it; and `r3_reaches_end`'s 10, which refuse an uncertified \
         end or box side before reading either. The other 45 do not ask: `one_arc`'s 4 are \
         `T: Bounds` reads of the pcurve's evaluation scalar, the midpoint of a chart point \
         that selects where a line is drawn (blind spot 1). `face_roots`' 2, `face_walk`'s 7, \
         `held_at`'s 4, `grow`'s 6, `distinct`'s 2 and `fold_piece`'s 4 read the sides of a \
         box its callers hand over certified: `one_arc_r3`'s boxes, met with the slab through \
         `Box3::intersection`, which refuses an uncertified side by name, and \
         `r3_reaches_end`'s slice and box about the end, cut from a box and an end it asked; \
         and of pieces cut and grown from those finite ends, against a Krawczyk image. Each \
         selects a face, a cut, an edge touched or a piece to read, read again by a test that \
         asks. `inside`'s 4 and `misses`' 4 compare a Krawczyk image with the box it was read \
         over, and `meet_sides`' 4 and `stalled`'s 4 meet an image with the enclosure it \
         narrows and compare the two: each image only `image_with` or `Fold::krawczyk` makes, \
         which hand it over only certified, and each box a piece's sides or a plane box \
         `about_piece` built, which asks",
    ),
    (
        "crates/geom-brep/src/ssi/one_arc/fold.rs",
        24,
        22,
        "the 22 that ask: `about`'s 2, `about_piece`'s 4, `sector`'s 4, `holds`' 8 and \
         `join`'s 4, each refusing an uncertified box, gradient or interval by name before \
         reading it. The other 2, `mid`'s, select the fold's centre and the preconditioner's \
         point, where any point is sound",
    ),
    ("crates/geom-brep/src/ssi/residual.rs", 10, 10, ""),
    ("crates/geom-brep/src/ssi/section.rs", 5, 5, ""),
    (
        "crates/geom-brep/src/within_band.rs",
        2,
        0,
        "`MissMeter::floor`'s pose anchors (2), the middles of a point's lifted coordinates \
         handed to `pose`: a selection of the form's expansion, which is the same polynomial \
         in every pose, so they decide nothing. The meter's ask is the chart's crossing \
         (`composite::chart`'s `is_certified`, in `MissMeter::of`), and the floor's own \
         (`distance_floor`'s), not these values",
    ),
    (
        "crates/geom-core/src/interval.rs",
        58,
        24,
        "the type's own body. The 24 that ask are the three refusal doors (`Bounds::ends`, \
         `certified_bracket`, `sign_within`, 2 each), the directed helpers `certified_hi`, `div_down`, `div_up` \
         and `add_up` (1 each), `stated_point`'s 2 (a frame's stated entries, taken as \
         points only where the reading is certified and its ends are one bit pattern), \
         `meet_readings`' 8 (the four ends it meets, and the four \
         its disjointness defect names), which refuses an uncertified reading by name before \
         reading either, `is_finite_enclosure`'s 2 (its own ends, behind its ask), \
         and `square_frame`'s 2 (each entry's middle, read only \
         once every entry `is_finite_enclosure`). The other 34 are not certification reads at all — blind spot 1: \
         they are the evaluation scalar's own implementation reads of the `DInterval` it wraps \
         (the `Bounds` forwarders, `repr_bits`, `copysign`, the kink selectors, the two \
         `select_le_zero` arms, and `is_bounded`'s endpoint finiteness, which only refuses: a \
         mint that reads it refuses an unbounded enclosure and certifies nothing), which test \
         NaI and empty themselves and carry the decoration forward rather than certifying; \
         the polar enclosure's 5 (`enclose_rotation`'s `η`, determinant and remainder, \
         `enclose_unit`'s `η` and remainder) bound a lift's width, and a refused bracket's NaN \
         fails the comparisons they gate or widens the answer to NaI, which poisons. \
         `less_sin`'s 1 is of that kind: the magnitude's upper end picks between two arms that \
         each enclose `x − sin x` over the whole set and each carry the operand's decoration \
         through their arithmetic, so no arm certifies what the operand did not, and a NaN end \
         (NaI, empty) compares false and takes the difference, which propagates it \
         (`less_sin_rows`). `told_reading`'s 2 hand both ends to `told::Reading::enclosure`, \
         which has no accessor and only renders: a told reading of an enclosure's ends, not a \
         certifying branch, and a NaN end reads as unreadable",
    ),
    (
        "crates/geom-core/src/interval/certification.rs",
        20,
        20,
        "the reads that serve a door, each refusing first: `narrowed_to` (the one body of \
         `clamped_to` and `meet`), `between` (the interior-ratio clamp skip, the corner choice, \
         the exact-end and point-source fast paths, and the four corners), `width` and `mag`",
    ),
    (
        "crates/geom-core/src/lift.rs",
        5,
        0,
        "none certification reads, blind spot 1: each is a `T: Bounds` read of the value a \
         lift is handed. `Bracket::of`'s 2 read a bracket into an enclosure without certifying \
         it, as its docs say, in test builds' fixture maps; `LowerEnd::try_of`'s 2 take a \
         stored size's lower end, refusing a bracket across zero, and `LowerEnds::of`'s 1 a \
         number's, for `geom::Curve3::stated_lower_ends` (`clearance`'s stated rims), which \
         reads them only at a point scalar (`Witness::Inexact`), where the two ends are the \
         one stored value",
    ),
    ("crates/geom-core/src/spline/algebra.rs", 1, 1, ""),
    ("crates/geom-core/src/spline/blossom.rs", 2, 2, ""),
    (
        "crates/geom-core/src/spline/compose.rs",
        3,
        0,
        "`mid`'s 2 are the `f64` middles a span's `TorusPose::of` is read from: a selection of \
         the expansion and its anchor, the same polynomial whichever is read, so they decide \
         nothing. Pinned red at main's count since PR 7801 (INSIDE): the third, the \
         weight's `w.lo() > 0.0`, is not yet dispositioned \
         (`work/inside/the-endpoint-census-has-no-line-for-spline-compose`)",
    ),
    ("crates/geom-core/src/spline/compose/patch.rs", 6, 6, ""),
    ("crates/geom-core/src/spline/compose/tensor.rs", 18, 18, ""),
    (
        "crates/geom-core/src/sym.rs",
        2,
        0,
        "both are `door_bracket`'s, the ends of the enclosure `read::bracket` returned: it asks \
         the value's `is_certified()` and answers `None` where it does not certify, and what it \
         returns is `meet`'s `from_bounds` of two ends in order, so it certifies by \
         construction",
    ),
    (
        "crates/geom-core/src/sym/read.rs",
        48,
        22,
        "the 26 that do not ask read a first-order form's range or a part `make` admitted \
         (`make` and `fresh` return `None` for a part that is not certified, so every `Affine`'s \
         `v` certifies by construction), `remainder_band`'s bands, each built from finite parts \
         `make` admitted (it returns before building one from a midpoint or radius that is not \
         finite), or, in `meet`, the value's enclosure after the door \
         asked `is_certified` and a method's enclosure",
    ),
    (
        "crates/geom-core/src/sym/signed.rs",
        22,
        12,
        "the 10 that do not ask read a bracket `enclose_deep` returned (`read_decision`'s 6, the \
         decision read's halves, `square_tightened`'s 2, whether a half straddles zero before \
         its square's root is read, and `classify`'s 2, the profiling instrument's denominator), \
         and `enclose_deep` hands back `None` for a refused bracket \
         (`is_certified().then_some`), so every bracket read there certifies by construction",
    ),
    (
        "crates/geom-core/src/test_support.rs",
        8,
        2,
        "the 6 that do not ask are `box_holds_a_unit`'s: a test's exact reading of where an \
         interval box lies against the unit circle, which reads the box's ends as numbers \
         and certifies nothing",
    ),
    ("crates/geom/src/azimuth.rs", 3, 3, ""),
    (
        "crates/geom/src/curves/nurbs.rs",
        4,
        2,
        "the 2 asked are `held_cover`'s key, a window end's two bounds beside its certification. The other 2 are `restricted`'s knot clip ends, safe whatever the ask: they select a span and \
         are re-admitted, clamped to the span's own knots, by the blossom door (`admit`), which \
         refuses one outside it. Its hull weight (`h[3]`) is asked through \
         `certainly_positive`, which reads no endpoint here",
    ),
    ("crates/geom/src/curves/second_derivative.rs", 1, 1, ""),
    (
        "crates/geom/src/net.rs",
        2,
        0,
        "the 2 are `cell_origin`'s, a cell image's middle to `f64`: the point a rational net's \
         derivative over the cell is read about, which certifies nothing and needs not \
         (`rational_slope` refuses unless the weight hull is certainly positive)",
    ),
    ("crates/geom/src/surfaces/along.rs", 2, 2, ""),
    (
        "crates/geom/src/surfaces/nurbs.rs",
        20,
        2,
        "the 2 that ask by name are `certified_finite`'s, beside its `is_certified()`. \
         `quotient_pieces`' 8 do not ask: 4 take a cut only where both span knots are points, \
         2 read those points' values and 2 the meet ends, the clip's point brackets. A point \
         knot that does not certify is still safe there: the held knots scale every \
         derivative row `N_d` is formed from, so its decoration flows into every `a_k`, and \
         `quotient_slopes` refuses the hull when `certified_finite` fails. The rest do not ask \
         by name: the restriction's weight guard is \
         `spline::algebra::certainly_positive`, the one spelling of it, which asks \
         `is_certified()` there. Eight are `read_rect_net`'s and `read_rect_jet`'s 4 knot reads \
         each: the domain check and the span clip select cells and clip ends, which are minted \
         as fresh point brackets and re-admitted to the span's own knots by the blossom door \
         (`admit`). The other 2 are `restricted_jet`'s cell middle, the point its derivative is \
         read about (`net::cell_origin`), which certifies nothing and needs not: what the jet \
         claims is gated by `rational_slope`'s positive-weight guard, and a control point that \
         does not certify carries its decoration through the restriction into the answer",
    ),
    (
        "crates/step-import/src/on_built.rs",
        6,
        0,
        "each is read off an `Ends`, which only an enclosure that certifies yields",
    ),
    (
        "crates/step-import/src/recognize_curve.rs",
        5,
        0,
        "none in a function that asks, each safe at the site: `circle_distance_of`'s three \
         take the lower root only where `r − δ_s` and the radicand read positive at their low \
         ends, and otherwise `0`, which refuses at every band; `δ_s` divides by the radius as an \
         exact point, and a zero radius makes it empty, whose ends read NaN, so neither \
         comparison holds and the refusing `0` is taken. `try_line`'s two are the high ends of \
         sums and products of exact points (the overshoot past either end), checked finite",
    ),
    (
        "crates/topo/src/clearance.rs",
        71,
        27,
        "the 27 that ask are `poisoned` (2), `exact`'s knots (4), `iso_bounded_domain`'s \
         winding (2), `extent_of` (6: the hull's 2, each end asked, and a joint's \
         met reading compared with the row's stored one, 4, both of values `certified_lift` \
         crossed, the test whether the meet moved it), the share-nothing bracket's \
         `lower_end` (4: the supports' gap's low end, behind its own `is_certified()`, and \
         the boxes' separation's, which `poisoned` has passed), `PointTies::cuts` (8: each \
         cut's parameter read once its `inside` test has asked `is_certified()`, the span test's \
         4, the sort's 2 and the apart test's 2) and `part_gap` (1: the low end of a plane \
         part's gap, read once the gap certifies). Of the other 44, `mid_of`'s 2 read an \
         enclosure's midpoint, the walk's one spelling of a selection: the `coincidence` and \
         `meeting_stations` seeds, `direction`'s chart line heading for the turn that chooses \
         `split_axis`'s halving axis and `support_separation`'s directions (each cell's \
         normal and the line between the boxes' centres), each a choice along which what \
         is decided is true whatever it is; \
         `Hull::support`'s 2 \
         join a cell's cover's range along `n` into one enclosure, its low end's low and its \
         high end's high, outward; `overlap`'s 4 \
         intersect two rows' readings of one joint's coordinate, values `certified_lift` \
         crossed, for `extent_of`, whose hull asks each end; `split_axis`'s 2 are a selection, \
         where the halves cover the cell on either axis, and so are `singular_lines`'s 2, a \
         sheet apex's latitude read only to choose that axis; `min_separation`'s admission (2), \
         `Bracket::pair`'s (1), `witness`'s (2) and `overflow`'s (1) read a separation `poisoned` has \
         passed; `window_of`'s windows (6) and `row_at_interval`'s span (2, outward) read values `certified_lift` crossed, which refuses the face unless every crossing \
         certifies, and `window_of`'s two support ends (2) read the boundary's cover, which \
         `boundary_of` returns only where every lifted value certifies; `sheet_latitude`'s \
         apex (1) is the high end of the lifted radii's apex latitude, stepped outward an ulp; `further`'s 2 and \
         `searched_separation`'s 2 are the choice of direction, and `support_gap`'s 4 the choice \
         of orientation and the supports' gap it reads after `poisoned` has passed both, a lower \
         bound along any direction; and `box_dependent`'s 2 store a straddling separation's ends as the \
         refusal's payload, which certifies nothing; `embedded_asking`'s 3 choose the witness pair \
         by its separation's upper end (2), a selection `confirms` then decides at the strict \
         site, and report the confirmed separation's upper end (1); and `blocking_width`'s 2 read a \
         lifted vertex coordinate's width against the band's escalation only to name which \
         width blocked a refusal, a label that certifies nothing",
    ),
    (
        "crates/topo/src/injective.rs",
        478,
        199,
        "Pinned at main's count after EMBEDGATE's PRs 9903, 9990, 10029 and 10064 \
         (GREEN, \
         `work/green/main-red-the-endpoint-census-reads-injective-at-477-and-197-against-471-and-193`). \
         Of their reads, \
         `past_the_ball`'s 2 (PR 9903, the reads `pencil` held) are read only where the \
         reach and the ball certify, `tangent_at_the_node`'s 2 (PR 9903) each after its \
         component asks, and `ImageOf::is_of`'s 2 (PR 10064) are a cache key compared bit for \
         bit beside the certification flag. `ImageOf::derived`'s 2 are `plane_curve`'s, moved \
         by PR 10064. NOT DISPOSITIONED: `tied_at_vertex`'s 4 (PR 9990), the chart point's \
         ends handed to `tied_read` as the side's span, and `misses_by_a_rounding`'s 1 (PR \
         10029), a rate's upper end compared with the chart's slack. \
         Pinned red at main's count since PR 9030 (`oneround/chart-turns`, merged at \
         c460cd0d68): 11 new reads are not yet dispositioned \
         (`work/green/main-red-the-endpoint-census-reads-382-in-topo-injective-against-a-pin-of-372`, \
         that row's to say; the eleven are inside this count). \
         the reads that ask are each read behind their own `is_certified()`: the side \
         parameters (`iso_params`, `segment_params`), the placements and clips \
         (`present_plane`, `lines_within`, `along`, `forward`; a strip middle's cap height \
         read behind its rise, decided at the funnel, and the cell's far side beside it, \
         behind the span's ask of the same frame), a plane part's cuts \
         (`face_side_of`'s curve reach and `clip_to_cell`'s frame ranges, each cutting \
         nothing where it does not certify), the pose's (`on_sphere`, \
         `posed_cell`, `posed_extent`, and `at_its_pole`'s longitudes, apart only where their \
         difference certifies), a singular latitude's range (`on_canonical_sheet`, no hull \
         granted where one does not certify), a graph's gradient norm (`gradient_norm`, its \
         two readings met only where both certify), the corners' cells (`present_plane_corner`, \
         `quadrant`), a chart row's box (`bounds`, read as no box where an end does not \
         certify), a one value (`one_value`), a lean (`curves_lean`, none where it does not \
         certify or is unbounded, each chord asked before the shorter is formed), an \
         exact-zero step (`stays_behind`) and the corner stop's readings of the other edges \
         (`PastVertex::off_strip`), a spline side's point read as one real only where each \
         coordinate certifies and its ends are one value (`spline_ends`), and an edge end's \
         reach of a collapsed side's line (`ends_on_collapse`, both asked), a sphere \
         cell's pole slivers and two faces of one sphere read as one chart \
         (`sphere_pole_slivers`, `pole_boxes`, `sphere_frontier` and \
         `one_sphere_meets_on_shared`, through their shared `pole_band`, `turned_by` and \
         `chart_range`: the pole latitudes' `s.hi()` and `n.lo()`, the twin latitudes, the \
         turn copies, and the boundary's joints, meridian lines, piece boxes and latitude \
         lines, each behind its own ask; the slivers' gate's four pole-latitude reads are a \
         cost-only selection, whose refusal reads the cell whole, and the pieces' two ends \
         are parameter reads, as in (2)), and a spline edge's chosen plane \
         (`spline_plane`'s normal norm, its low end read behind its own ask, so a normal \
         whose enclosure may hold zero is no plane), a strip's rectangle (`strip_rect`, an \
         edge end's place in the chart, no rectangle where it does not certify), and the \
         change of side's readings (`passes`' stations and `met_from`'s pieces, a value \
         that does not certify read as no side and no meeting, the value beside a piece at \
         its far side alone, one that does not certify no reason to keep the piece, and \
         `chart_placement`'s place in the other chart, none where it does not certify, and the box in space it places, \
         read only where its three coordinates certify), and a first partial at a collapsed \
         side (`unled_at_collapse` (2), one that does not certify read as holding zero, which \
         refuses the pair). Two functions hold reads their ask does not guard. \
         `present_plane_corner` hands `rise_from_vertex` the other edge's lifted span (2), a \
         parameter read, class 2. `dotted_to`'s ask is a part of its cache key, with the 2 \
         ends beside it, compared bit for bit; its other 4 hand `jet_along` the chart \
         rectangle's ends as `f64`s, which drops the rectangle's decoration. That is safe by \
         `Presented`'s map: a chart's own rectangle is `f64` ends; `quadrant`'s affine map is \
         made only where the cell read off its origin and axes certifies; and every other \
         affine map is a plane's (`present_plane`, `chart_line`), whose arm of `jet_along` \
         reads neither `u` nor `v`. The direction `n` goes in whole, and `jet_along` answers \
         only partials that certify. A corner at a shared vertex is \
         decided on the plane through it, and under the graph off its root \
         (`corner_value`, its root read at V's outer end parameter held to the piece: 2 \
         parameter reads, as the run's end is, class 2; across a run's junction also off the \
         next edge's root, read at that edge's outer end parameter held to its reach, \
         `graph_run`: 2 more, class 2), by `is_zero`, whose `decide` \
         refuses a value that does not certify; the decision itself reads no \
         endpoint. The others are \
         safe at their sites by four classes. \
         (1) BEHIND AN ASK WHERE THE VALUE WAS MADE: `present_chart_in` reads only lines \
         `placed_line` admits (`Unplaced::Uncertified` refuses the cell), and a singular \
         side, a sphere pole's `±π/2`, a cone apex's `0`, a spindle sheet's `±v*` \
         (`atan2(√max(radicand, 0), −R)`, sound because the radicand is positive on a \
         spindle and `R` is decided clear of zero, so the origin box never arises) or a \
         spline chart's collapsed side at its held knot bound, asked `is_certified()` \
         (`spline_ends`; read again by `side_line` (2), which only a spline's end reaches), as do \
         `within_touch`, `vacuous`, `present_line_corner` and `wall_past` of a placed line; \
         `joints` and `run_on` read behind `forward`'s and `along`'s asks, and so does \
         `reaching_ranges` (6), its edges' ranges `along`'s and its stopping line one \
         `placed_line` admits, read against the edge's end only to ask that the two meet; `corner_cut` reads \
         only the lines `chart_corners` admits (a corner whose line does not certify is no \
         corner), both where it cuts and where `within` holds the other line in the cell; `move_side` moves a side to a clip's line `placed_line` admits or a corner's \
         line `rect_corners` asks; `continues`, \
         `lies_back` and `alone_run` read `away_product`, which answers only a certified \
         product, and `lies_back` reads an undecided one as lying back, its callers' \
         refusing answer. `holds_in_chart` (2) and `unit_iv` (1) read a plane face's \
         lifted vertices against its frame, each lifted through `from_certified` (`clearance`'s \
         `boundary_of` admits a face only where every lifted value certifies), so their \
         differences and dot products certify; `unit_iv`'s length is a root of a sum of \
         squares, read as no unit vector unless its low end is above zero. \
         `rise_from_vertex` (1) reads the upper end of a quotient by a run `enclosure_sign_as` \
         has just decided positive, which refuses one that does not certify; its other factor \
         is a rate box `bounds` asked, or the whole line, in the affine frame \
         `present_plane_corner` asks the cell in, and a slope that is not finite is refused. \
         (2) PARAMETER READS: an edge's lifted span (`clearance`'s `boundary_of` admits a face \
         only where every lifted value certifies), pieces cut from it, or a parameter formed \
         by sums and an exact `±1` product (`Wall::at_v`): `wall_paths`, `present_wall`, \
         `monotone_run`, `ChartCurve::reduced`, `wedge_advances`, an arc's outer ends \
         (`CarrierLaps::of_rim` (2), `present_curved_as`, `lens_leaves` (2), `lens_graph` (2)), a closed edge's half point (`join_smooth` (2)), and a \
         lens's two runs (`lens_runs` (2)), each from the span's end to its last piece's far \
         end, and a run's next edge's own image (`next_image` (2)), over its whole lifted \
         span; a line edge's middle (`anchored::line` (2)); a run member's piece and lap, cut \
         from `f64` ends (`ChartCurve::boxes` (2), `rate_lap` (2), and `lapped` (6), which \
         reads none where the piece's lap is not the row's own); and a carrier's laps past its \
         span (`CarrierLaps::eval` (2), `edge_piece`'s piece a lap on (2), `graph_pieces`' \
         middle (2), and `CarrierLaps::parts` (5), whose lap width is a difference of `f64` \
         ends, and whose quotients by it are read only where its low end is above zero, so \
         they certify there, and are finite). \
         (3) A CHART ROW'S IMAGE OR RATE: `ChartCurve::at` and `rate` read a box `bounds` \
         refused as the whole line, which no strict read passes (`present_walls`' far ends, \
         `runs`, `Ends::before`); its one reader that would admit on it, a lean, asks. The \
         corner stop's (`PastVertex`'s `at_reading`, `meets`, `short_of`, `within`, `leaves` \
         and `strip`) read the vertex's column reading, a row's image, and a row's rate, \
         against readings `off_strip` and `places_line` ask, or `corner_extreme`'s held value \
         off a plane, an `Iso` minted only under `certified_lift`. A whole-line reading \
         refuses `at_reading` and `leaves`, but `within` and `short_of` pass on it, so there \
         the stop's soundness rests on the argument at any width (`stops_by`), and the strip \
         `strip_empty` must find empty only widens. `corner_extreme`'s convexity (1) asks \
         nothing: it is safe by mint, the product of the other edge's direction, read off a \
         `certified_lift` line in the face's lifted frame, and a rate `leaves` has passed. \
         (4) SELECTIONS, SEEDS AND CONSTANTS, which choose what is examined and decide \
         nothing (`mid`, `overlap`, `graph_read`'s nearest run, which `apart` then decides, \
         `shared_line`'s 6, which choose where a split cuts), \
         admit a spiric cap's form \
         (`CapImage::of` (2), whose `psi` names all three radii and is decided through `over`, \
         which asks, or `is_zero`'s `decide`, which refuses) or choose its height's sign \
         (`CapImage::psi` (2): `e2` names the height, and `over(spine, small)` refuses it where \
         it does not certify), read a constant latitude \
         (`chart_regular`), or choose between a refusal and a decision (`join_smooth` (1), the \
         end directions read as not opposed: false, `join_of` finds no join, and at the vertex \
         alone `vertex_alone` guarantees, with no shared edge, `present_curved_as`'s \
         `sharing` refuses the cell `Local`; true, the conjoined `decide` of `sine * chord` \
         decides, and its margin's cross product reads every component the dot does, so the \
         margin does not certify where the dot does not, and `decide` refuses it). \
         The order-two corner reading signs through `enclosure_sign_as`, which refuses \
         an enclosure that does not certify; `bends_onto_face` reads the bend's lower end \
         only once that sign is decided positive, and `ChartCurve::second_rate` reads a \
         parameter span's ends, minted from `f64` bounds, to read the row's box over it, \
         as `rate` does. \
         NOT DISPOSITIONED: `speeds`, the jet norms' upper ends minted as `f64` levers, \
         `work/embed/injective-reads-past-the-trv-census-decide-on-clamped-enclosures`",
    ),
    (
        "crates/topo/src/injective/one_run.rs",
        2,
        0,
        "`reaches_under_a_turn`'s 2 are parameter reads: an edge's lifted span, which \
         `clearance`'s `boundary_of` admits only where every lifted value certifies, its outer \
         ends cut into pieces. The answer only types an edge unread at any depth or lets the \
         cell be read: what is presented is held by the checks on its rectangle \
         (`graph_read`'s `clear`, `apart` and `chart_regular`)",
    ),
    (
        "crates/topo/src/order_two.rs",
        2,
        2,
        "`depth_within` reads the first derivative's two ends for its larger magnitude \
         only after asking `first.is_certified()`",
    ),
    (
        "crates/topo/src/props.rs",
        14,
        3,
        "The 3 that ask are `deciding_walk`'s confirmation reads, which refine on a re-derivation \
         that does not certify. The other 11: `vertex_rings`' 2 compare two lifted points' \
         ends bit for bit, to keep a polygon's repeated point once: an identity, not a bound, \
         and a point kept twice or once adds the same nothing to the sum. `far_from`'s 2 read the distances that decide \
         whether a region is carried, a choice of reference point, and the carry it selects is \
         refused by name in `carry_of` unless it certifies; `SignCertificate::interval_volume`'s \
         2, its ends, are a refusal's payload (`outward_volume`, the bracket `Undecided` \
         reports) and certify nothing; `closed_form_reads`' 4, its `ends` closure's `lo` and \
         `hi` of a face's flux and area, read the walk's lifted sums and the closed form run \
         again (as they stand, and `lifted_closed_form`) into the `(lo, hi)` pairs a \
         `ClosedFormRead` reports. That function is test vocabulary, built only under `test` or \
         `test-support`, and its rows compare the two readings bit for bit or match the \
         refusal `lifted_closed_form` returns: no branch is taken on an end, so a pair that \
         does not certify is reported as an enclosure and certifies nothing. \
         `whole_width_len`'s 1 is the upper end of three times the summed volume pad, two exact \
         points rounded outward: an upper bound, the half-width of the symmetric flux bracket \
         `mean_boundary_displacement` meters, which refuses a width that is not finite, so a \
         NaN pad is refused and a wider bound only meters the surface coarser",
    ),
    ("crates/topo/src/props/quad_lane.rs", 25, 25, ""),
    (
        "crates/topo/src/separation.rs",
        4,
        4,
        "all 4 are `image`'s, which asks `is_certified()` by name and returns the poison box \
         where any corner's image does not certify: the bracket of each motion coefficient \
         (`br`, 2), a coefficient's `[lo, hi]` read into an `Interval`, and the hull of the \
         corners' images (2), each image's low end into the box's low and its high end into \
         the box's high, outward",
    ),
    ("crates/topo/src/test_support_fixtures.rs", 2, 2, ""),
];

/// The repo root: this crate's directory, two levels up.
fn repo_root() -> std::path::PathBuf {
    let crate_dir = source::crate_dir(env!("CARGO_MANIFEST_DIR"));
    crate_dir
        .parent()
        .and_then(std::path::Path::parent)
        .map(std::path::Path::to_path_buf)
        .expect("crates/<name> sits two levels under the repo root")
}

/// Every `crates/*/src` file whose production code reaches certification
/// arithmetic, and every file in [`HOLDERS`], with its production lines. **The shared lexer's CODE view**, not the raw
/// text: a `.lo()` or a door inside a doc comment or a string literal is
/// neither a read nor a call. Blanking keeps every byte in place, but
/// [`production`] then drops the lines of test-only items, so an offset
/// into the joined production lines is an offset into the production
/// text and NOT into the file; a read is pinned by its count, never by
/// its place
/// (`crates/test-utils/tests/reader_census.rs` is the ledger this entry
/// sits in).
fn population(root: &std::path::Path) -> Vec<(String, Vec<String>)> {
    let sources = production_sources(root);
    let mut out = Vec::new();
    for (rel, code) in sources {
        let lines = production(&code);
        if !reaches_certification(&lines) && !held(&rel) {
            continue;
        }
        out.push((rel, lines));
    }
    out.sort();
    out
}

/// Every `crates/*/src` file, repo-relative with `/` separators, with
/// its CODE view — less the files a test-only `mod x;` mounts
/// ([`test_only_mounts`]), which are test code however they read: the
/// production set `scripts/gates/lib.sh`'s `gate_production_sources`
/// hands the gate.
pub(crate) fn production_sources(root: &std::path::Path) -> Vec<(String, String)> {
    let crates = root.join("crates");
    let mut dirs: Vec<std::path::PathBuf> = std::fs::read_dir(&crates)
        .expect("crates/ is readable")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.join("src").is_dir())
        .collect();
    dirs.sort();
    let mut all = Vec::new();
    for d in dirs {
        for path in source::rust_sources(&d.join("src")) {
            let raw = std::fs::read_to_string(&path).expect("a readable source file");
            let rel = path
                .strip_prefix(root)
                .expect("a walked file lies under the repo root")
                .to_string_lossy()
                .replace('\\', "/");
            let code = source::code_only(&raw);
            all.push((rel, raw, code));
        }
    }
    let mut files = Vec::new();
    let mut dirs = Vec::new();
    for (rel, raw, code) in &all {
        for (target, own) in test_only_mounts(rel, raw, code) {
            if !own {
                files.push(target.clone());
            }
            dirs.push(format!("{}/", target.trim_end_matches(".rs")));
        }
    }
    all.into_iter()
        .filter(|(rel, _, _)| {
            !files.contains(rel) && !dirs.iter().any(|d| rel.starts_with(d.as_str()))
        })
        .map(|(rel, _, code)| (rel, code))
        .collect()
}

/// Whether a CODE-view text carries a TEST-ONLY `cfg` attribute:
/// `lib.sh`'s `GATE_CFG_TEST_RE` less its `GATE_CFG_TEST_NOT_RE`, one
/// predicate in two languages. `test` counts alone or inside an
/// `all(…)` — directly after `cfg(`, or after a `(` or a `,` and any
/// whitespace, and followed by `,` or `)`, within the attribute's first
/// `]` — and an attribute holding `any(` or `not(` anywhere in that
/// span refuses the whole text: `not(test)` marks production code and
/// `any(test, …)` an item that also exists without the test build.
fn is_test_only_cfg(text: &str) -> bool {
    let bodies: Vec<&str> = text
        .match_indices("#[cfg(")
        .map(|(at, open)| {
            let body = &text[at + open.len()..];
            &body[..body.find(']').unwrap_or(body.len())]
        })
        .collect();
    let test_at = |body: &str| {
        body.match_indices("test").any(|(q, _)| {
            let closes = matches!(body[q + 4..].chars().next(), Some(',' | ')'));
            let opens =
                q == 0 || matches!(body[..q].trim_end().chars().next_back(), Some('(' | ','));
            closes && opens
        })
    };
    bodies.iter().any(|b| test_at(b))
        && !bodies
            .iter()
            .any(|b| b.contains("any(") || b.contains("not("))
}

/// The production half of the CODE view, cut the way `lib.sh`'s reader
/// cuts it under `--skip-cfg-test`, line for line: a line carrying a
/// test-only attribute ([`is_test_only_cfg`]) opens a skip at the
/// current brace depth, and the skip ends on the line where the braces
/// it opened close again — or, if no brace opened, on the first line
/// with a `;`. So a `#[cfg(test)]` module, function, `use`, `impl` or
/// `const` is dropped whole, and so is anything that shares its last
/// line (the reader's own property, and its one-line blind spot). Over
/// a blanked view every brace is a real brace.
pub(crate) fn production(code: &str) -> Vec<String> {
    let mut out = Vec::new();
    let (mut depth, mut skip_depth) = (0i64, 0i64);
    let (mut skipping, mut seen_open) = (false, false);
    for line in code.lines() {
        let opens = i64::try_from(line.matches('{').count()).expect("a line's brace count");
        let closes = i64::try_from(line.matches('}').count()).expect("a line's brace count");
        if !skipping && is_test_only_cfg(line) {
            skipping = true;
            seen_open = false;
            skip_depth = depth;
        }
        if skipping {
            seen_open |= opens > 0;
            depth += opens - closes;
            if (seen_open && depth <= skip_depth) || (!seen_open && line.contains(';')) {
                skipping = false;
            }
            continue;
        }
        depth += opens - closes;
        out.push(line.to_string());
    }
    out
}

/// Where each test-only `mod x;` in one file mounts its module, as
/// `lib.sh`'s `gate_test_only_mounts` places it: the target file, and
/// whether that file is the declarer itself (`mod lib;` in `lib.rs`,
/// which excludes only the directory form). Read over the CODE view,
/// cut at `{`, `}` and `;` like the statement view, so the attributes a
/// declaration carries are the text since the last delimiter.
///
/// Rustc's resolution: `mod bar;` in a crate root or a `mod.rs` names
/// the sibling `dir/bar.rs`, in any other `dir/foo.rs` it names
/// `dir/foo/bar.rs`; each enclosing inline `mod y { … }` adds `y/`; and
/// a `#[path = "P"]` names `P`, relative to the declaring file's
/// directory at top level and to the inline module's directory inside
/// one. A declaration under a brace that is not a module is refused
/// loudly, as the gate refuses it: rustc mounts such a module only
/// through `#[path]`, and a mount this row cannot place is a production
/// set it does not know.
fn test_only_mounts(rel: &str, raw: &str, code: &str) -> Vec<(String, bool)> {
    if !code.contains("#[cfg(") {
        return Vec::new();
    }
    let dir = rel.rsplit_once('/').map_or("", |(d, _)| d);
    let file_name = rel.rsplit('/').next().unwrap_or(rel);
    let positional = if matches!(file_name, "mod.rs" | "lib.rs" | "main.rs") {
        dir.to_string()
    } else {
        rel.trim_end_matches(".rs").to_string()
    };
    let mut chain: Vec<Option<String>> = Vec::new();
    let mut pending: Option<String> = None;
    let mut start = 0usize;
    let mut out = Vec::new();
    let b = code.as_bytes();
    let mut i = 0usize;
    while i < b.len() {
        match b[i] {
            b'{' => {
                chain.push(pending.take());
                start = i + 1;
            }
            b'}' => {
                chain.pop();
                pending = None;
                start = i + 1;
            }
            b';' => {
                let stmt = &code[start..i];
                if let Some(name) = pending.take()
                    && is_test_only_cfg(stmt)
                {
                    let Some(names) = chain.iter().cloned().collect::<Option<Vec<String>>>() else {
                        panic!(
                            "{rel} declares a test-only `mod {name};` inside a brace that is not a \
                             module, where rustc mounts a non-inline module only through #[path]; \
                             where it lives was not decided, and neither is this row's production set"
                        );
                    };
                    let inner = names.join("/");
                    let target = if stmt.contains("#[path") {
                        let lits = source::blanked(source::code_and_literals, rel, raw);
                        let payload = path_payload(&lits[start..i]).unwrap_or_else(|| {
                            panic!(
                                "{rel}'s test-only `mod {name};` has a #[path] whose payload is \
                                 not a plain literal"
                            )
                        });
                        let base = if inner.is_empty() {
                            dir.to_string()
                        } else {
                            format!("{positional}/{inner}")
                        };
                        normalized(&format!("{base}/{payload}"))
                    } else if inner.is_empty() {
                        format!("{positional}/{name}.rs")
                    } else {
                        format!("{positional}/{inner}/{name}.rs")
                    };
                    let own = target == rel;
                    out.push((target, own));
                }
                pending = None;
                start = i + 1;
            }
            b'm' if code[i..].starts_with("mod")
                && source::boundary_before(code, i)
                && code[i + 3..].starts_with(char::is_whitespace) =>
            {
                let after = source::skip_ws(code, i + 3);
                let name = source::ident(code, after);
                if !name.is_empty() {
                    pending = Some(name.to_string());
                    i = after + name.len();
                    continue;
                }
            }
            _ => {}
        }
        i += 1;
    }
    out
}

/// The payload of the first `#[path = "…"]` in a literal-keeping slice.
fn path_payload(lits: &str) -> Option<&str> {
    let at = lits.find("#[path")?;
    let rest = lits[at + "#[path".len()..].trim_start().strip_prefix('=')?;
    let end = rest.find(']')?;
    source::plain_string_literal(&rest[..end])
}

/// A `/`-joined path with its `.` and `..` segments taken out, as
/// `lib.sh`'s `gate_norm_path` has it: an exclusion is compared to the
/// walked paths as text, and an unnormalised one excludes nothing.
fn normalized(path: &str) -> String {
    let mut seg: Vec<&str> = Vec::new();
    for s in path.split('/') {
        match s {
            "" | "." => {}
            ".." if seg.last().is_some_and(|l| *l != "..") => {
                seg.pop();
            }
            s => seg.push(s),
        }
    }
    seg.join("/")
}

/// **Every endpoint read in a file's production lines, one per site**:
/// each `.lo()` and each `.hi()` call, with whether the innermost `fn`
/// item enclosing it asks `is_certified()`. Read off the text, not its
/// lines, so a read rustfmt reflows onto another line is the same read
/// and two reads on one line are two. The items are the shared walk's
/// ([`source::fn_items`] over [`source::item_body`]), and an item the
/// walk cannot terminate is an error, not a skip: the reads after it
/// would otherwise be attributed to nothing with no count moving.
fn endpoint_reads(lines: &[String]) -> Result<Vec<(usize, bool)>, String> {
    let text = lines.join("\n");
    let items = source::fn_items(&text)?;
    let mut out = Vec::new();
    for needle in [".lo()", ".hi()"] {
        for (at, _) in text.match_indices(needle) {
            let asks = items
                .iter()
                .filter(|(_, body)| body.contains(&at))
                .min_by_key(|(_, body)| body.len())
                .is_some_and(|(_, body)| text[body.clone()].contains("is_certified()"));
            out.push((at, asks));
        }
    }
    out.sort_unstable();
    Ok(out)
}

#[test]
fn every_production_endpoint_read_is_counted_and_dispositioned() {
    let root = repo_root();
    let mut found: Vec<(String, usize, usize)> = Vec::new();
    for (name, lines) in population(&root) {
        let reads = endpoint_reads(&lines)
            .unwrap_or_else(|why| panic!("{name}: the census cannot place a read: {why}"));
        if reads.is_empty() {
            continue;
        }
        let asking = reads.iter().filter(|(_, asks)| *asks).count();
        found.push((name, reads.len(), asking));
    }
    let pinned: Vec<(String, usize, usize)> = ROSTER
        .iter()
        .map(|(p, reads, asking, _)| ((*p).to_string(), *reads, *asking))
        .collect();
    assert_eq!(
        found, pinned,
        "the certification endpoint-read census moved. This is not a number to \
         silence. A certification bracket's refusal is its DECORATION, so a bracket \
         that may not certify carries ordinary endpoints and a one-sided read of one \
         takes the certifying branch: a new read has to ask `is_certified()` by name, \
         or be argued safe at the site and its file's remainder note above extended. \
         A read that went AWAY needs the same note shortened. The classes and the \
         sweep's blind spots are in this file's docs."
    );
    // The census is about a population, so it says how big that
    // population is: a walk that found nothing would satisfy every
    // per-file row above by finding no rows at all.
    let total: usize = found.iter().map(|(_, reads, _)| reads).sum();
    assert!(
        total > 60,
        "the walk found only {total} endpoint reads across {} files — it is reading the \
         wrong tree",
        found.len()
    );
}

/// **A reflow moves no count**: the same reads spelled on one line and
/// split across several by rustfmt are the same sites with the same
/// answers, and two reads on one line are two.
#[test]
fn a_reflowed_read_moves_no_count() {
    let lines = |text: &str| text.lines().map(str::to_string).collect::<Vec<_>>();
    let one = "fn f(x: Interval) -> f64 {\n    if !x.is_certified() { return 0.0; }\n    \
               (x.lo(), x.hi()).0\n}\nfn g(y: Interval) -> f64 { y.lo() }\n";
    let split = "fn f(x: Interval) -> f64 {\n    if !x.is_certified() {\n        return 0.0;\n    \
                 }\n    (\n        x.lo(),\n        x.hi(),\n    )\n        .0\n}\n\
                 fn g(y: Interval) -> f64 {\n    y.lo()\n}\n";
    let asks = |text: &str| -> Vec<bool> {
        endpoint_reads(&lines(text))
            .expect("a well-formed fixture")
            .into_iter()
            .map(|(_, asks)| asks)
            .collect()
    };
    assert_eq!(asks(one), [true, true, false]);
    assert_eq!(asks(split), asks(one));
    // A `;` inside a bracketed type in the signature ends no item.
    let typed = "fn h(m: [[Interval; 3]; 3]) -> [f64; 2] {\n    \
                 if !m[0][0].is_certified() { return [0.0; 2]; }\n    [m[0][0].lo(), m[0][0].hi()]\n}\n";
    assert_eq!(asks(typed), [true, true]);
    // A nested `fn` is its own item: the outer one's refusal is not its.
    let nested = "fn outer(x: Interval) -> f64 {\n    fn inner(y: Interval) -> f64 { y.lo() }\n    \
                  if !x.is_certified() { return 0.0; }\n    inner(x) + x.hi()\n}\n";
    assert_eq!(asks(nested), [false, true]);
    // A trait's declaration ends at its `;` and takes no body: the
    // default methods after it are their own items.
    let defaults = "trait T {\n    fn bare(&self) -> Interval;\n    \
                    fn asks(&self) -> f64 {\n        let v = self.bare();\n        \
                    if !v.is_certified() { return 0.0; }\n        v.lo()\n    }\n    \
                    fn plain(&self) -> f64 { self.bare().hi() }\n}\n";
    assert_eq!(asks(defaults), [true, false]);
    // A `where` clause stands between the signature and the body.
    let bounded = "fn w<T>(x: T) -> f64\nwhere\n    T: Into<Interval>,\n{\n    \
                   let v: Interval = x.into();\n    \
                   if !v.is_certified() { return 0.0; }\n    v.lo()\n}\n";
    assert_eq!(asks(bounded), [true]);
    // An item that never closes is an error, not a skip.
    assert!(endpoint_reads(&lines("fn broken(x: Interval) {\n    x.lo()\n")).is_err());
}

/// [`HOLDERS`] is a list kept by hand, so it is held to the tree: an
/// entry whose file was renamed or deleted would drop out of the walk
/// with no count moving, and the population would shrink unannounced.
#[test]
fn every_listed_holder_exists() {
    let root = repo_root();
    let gone: Vec<&str> = HOLDERS
        .iter()
        .copied()
        .filter(|p| {
            let at = root.join(p);
            if p.ends_with('/') {
                !at.is_dir()
            } else {
                !at.is_file()
            }
        })
        .collect();
    assert!(
        gone.is_empty(),
        "{gone:?} in HOLDERS no longer exist. A renamed file takes its entry with it, \
         under its new path; a deleted one leaves the list, and the certification \
         brackets it held are either gone or now live somewhere that has to be listed"
    );
}

/// The census and the gate are two instruments over one population: the
/// files whose production code names the certification module are
/// exactly `scripts/gates/certification-doors.sh`'s `CERT_IMPORTERS`.
/// Read out of the gate's own text, so neither list can gain or lose a
/// file without the other — and read loudly: an array that parses to
/// nothing is a broken reader, not an empty population.
#[test]
fn the_door_importers_are_the_gate_s_allowlist() {
    let root = repo_root();
    let gate = std::fs::read_to_string(root.join(GATE)).expect("the gate is readable");
    let allowlist = gate_importers(&gate);
    assert!(
        allowlist.len() >= 10,
        "read {} entries out of {GATE}'s CERT_IMPORTERS array — the array moved or its \
         reader broke, and a cross-read over too few entries proves nothing",
        allowlist.len()
    );
    let importers = importers(&root);
    assert!(
        importers.len() >= 10,
        "the walk found {} files naming the certification module — it is reading the \
         wrong tree",
        importers.len()
    );
    assert_eq!(
        importers, allowlist,
        "the files whose production code names geom_core::interval::certification (left) \
         are not {GATE}'s CERT_IMPORTERS (right). The two are one population: a file that \
         imports the certification doors is added to the gate's list in the change that \
         makes it import them, and leaves it in the change that stops"
    );
}

/// This file, whose `gated_to!` [`the_suite_is_gated_to_every_crate_it_walks`]
/// reads.
const SELF: &str = "crates/geom-core/tests/certified_endpoint_census.rs";

/// The `gated_to!` at the top of this file is a list kept by hand, and
/// the change filter skips this suite on a pull request that touches
/// nothing it names. The walk reads EVERY `crates/*/src`, so a crate
/// added to the tree is walked from the day it lands — and, were the
/// list trusted, not gated: a certification read written in it would
/// wait for the nightly. So the list is held to the walk: exactly one
/// `crates/<name>/src/` per crate directory the walk reads, plus the
/// gate the cross-read row reads.
#[test]
fn the_suite_is_gated_to_every_crate_it_walks() {
    let root = repo_root();
    let text =
        std::fs::read_to_string(root.join(SELF)).expect("this suite's own source is readable");
    let code = source::blanked(source::code_only, SELF, &text);
    let lits = source::blanked(source::code_and_literals, SELF, &text);
    let marks: Vec<usize> = code.match_indices("gated_to!").map(|(at, _)| at).collect();
    assert_eq!(
        marks.len(),
        1,
        "{SELF} carries {} gated_to! invocations, not one",
        marks.len()
    );
    let open = source::skip_ws(&code, marks[0] + "gated_to!".len());
    let end = source::balanced_end(&code, open).expect("the gated_to! invocation closes");
    let mut named: Vec<String> = source::top_level_split(&code[open + 1..end], ',')
        .into_iter()
        .map(|r| {
            lits[open + 1 + r.start..open + 1 + r.end]
                .trim()
                .to_string()
        })
        .filter(|s| !s.is_empty())
        .map(|s| {
            source::plain_string_literal(&s)
                .unwrap_or_else(|| panic!("a gated_to! entry that is not a plain literal: {s}"))
                .to_string()
        })
        .collect();
    named.sort();
    let mut walked: Vec<String> = std::fs::read_dir(root.join("crates"))
        .expect("crates/ is readable")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.join("src").is_dir())
        .map(|p| {
            format!(
                "crates/{}/src/",
                p.file_name()
                    .expect("a crate directory has a name")
                    .to_string_lossy()
            )
        })
        .chain(std::iter::once(GATE.to_string()))
        .collect();
    walked.sort();
    assert!(
        walked.len() > 10,
        "the walk found {} crates — it is reading the wrong tree",
        walked.len()
    );
    assert_eq!(
        named, walked,
        "{SELF}'s gated_to! list, on the left, is not every crates/*/src this census walks plus {GATE} \
         (on the right). A crate the walk reads and the list does not name is walked on every run \
         and gated on none that touches it: name it in the list"
    );
}

/// `CERT_IMPORTERS=( … )`'s entries, sorted, from the gate's text, read
/// as bash reads an array body: each line's words up to the first one
/// that opens a `# comment`, with a quoted word's quotes taken off — so
/// an entry carrying a trailing note, or quoted, is the path bash sees
/// and not a false red. An unterminated array is a reader failure, not
/// a short list.
fn gate_importers(gate: &str) -> Vec<String> {
    let start = gate
        .lines()
        .position(|l| l.trim_start().starts_with("CERT_IMPORTERS=("))
        .expect("the gate declares CERT_IMPORTERS=(");
    let mut out = Vec::new();
    for line in gate.lines().skip(start + 1) {
        if line.trim() == ")" {
            out.sort();
            return out;
        }
        out.extend(
            line.split_whitespace()
                .take_while(|w| !w.starts_with('#'))
                .map(|w| w.trim_matches(|c| c == '\'' || c == '"').to_string()),
        );
    }
    panic!("{GATE}'s CERT_IMPORTERS array is never closed");
}

/// Every `crates/*/src` file whose production code names the
/// certification module, less the trait's home, sorted.
fn importers(root: &std::path::Path) -> Vec<String> {
    let mut out: Vec<String> = population(root)
        .into_iter()
        .filter(|(name, lines)| {
            name != TRAIT_HOME
                && statements(lines)
                    .iter()
                    .any(|s| names_the_certification_module(s))
        })
        .map(|(name, _)| name)
        .collect();
    out.sort();
    out
}
