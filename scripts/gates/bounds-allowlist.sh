#!/usr/bin/env bash
# bounds-allowlist.sh — the compound `…Bounds`/`…Enclosure` bound gate.
# ONE home for the INSTRUMENT; ci.yml's `lint` job runs every gate in
# this directory. It stays a grep (Ev's ruling on PR 2067: the four
# load-bearing text-matching gates stay greps, the alias gap registered
# where it is disclosed, rather than a `dylint` row).
#
# THE SITES CARRY THEIR RULINGS. There is no list of files here. Every
# record the matcher below reads as a compound bound is a SITE, and each
# site carries, on its line or on the comment lines above it in the same
# statement, the one comment grammar every census marker uses
# (`scripts/gates/README.md`, "What a census compares the tree against",
# PR 8965):
#
#   // bounds: CLASS — REASON
#
# CLASS names the ruling that ratified the seam, from BOUNDS_CLASSES
# below; REASON cites that ruling by its label, date or PR and says what
# the site reads, or that it reads no bracket and carries the bound to
# call one that does. A marker covers the statement it heads: the walk up
# from a site's first line passes comment-only lines and stops where
# another statement ends (a line ending in `;`, `{` or `}`, a blank
# line, a `fn` or an attribute line ABOVE the site's own), and the nearest
# marker it meets is the site's. The walk is `site_markers.py`'s, shared
# with `from-f64-allowlist.sh` and `from-computed-sites.sh`. A new site
# carries its marker in the change that writes it; a site that goes takes
# its marker with it.
#
# WHAT REDS, each with its own tag:
#
#   UNMARKED  a site no marker covers;
#   CLASS     a marker whose class is not in BOUNDS_CLASSES, whose reason
#             is empty, or that does not parse as `CLASS — REASON`;
#   STALE     a marker no site's walk reaches (its bound went sole, went,
#             or moved out of the statement the marker heads);
#
# and, after those, the ALIAS ROSTER's census and the definition skip's
# subject check, below.
#
# THE REASONS FOR A SEAM ARE NOT HERE, AND ARE NOT RESTATED HERE. The
# scope rule (a bound states which scalars the code means something at;
# excluding a scalar is free; what needs a ruling is a bracket read in
# code that also decides), the "brackets never decide" clause that is
# weighed BEFORE any necessity argument, and the necessity standard —
# show that the bracket READ is necessary and that it decides nothing,
# an argument that a bound compiles or that a tighter one breaks a
# caller not being the argument the rule asks for — are stated at
# geom-core/src/real.rs's `Bounds` scope rule. The ratified seams are one
# entry per ratification in its `bounds_allowlist` module, and every
# marker cites the ratification that earned its site by the RULING'S
# NAME. A name is what survives a move that a line number would not. A
# new site writing a compound bound fails here until it is ratified into
# that rule AND marked.
#
# THE GATE FIRES ON A SPELLING, NOT ON A READ. The rule asks a ruling of
# "a bracket read in code that also decides". What this instrument can
# see is a bracket DOOR beside another bound term on one parameter: it
# does not read bodies, so it fires on a function that names the pair
# only to call one that does. Many markers say of their site that it
# "reads no bracket": that is the argument for the site, made by a
# reader of the code, and no check here stands behind it. The rule's
# text is not to be read as claiming the gate checks reads.
#
# NOTHING CHECKS THAT CITATION, and the ledger says the same of itself
# (`real.rs`: "New entries are appended here, and nothing checks that").
# A marker whose class names the wrong ratification, or whose reason
# cites one that does not exist, reds nothing here or anywhere. What IS
# checked is that the class is a ruling this gate knows and that the
# reason is not empty, which is a check on the shape and not on the
# citation: the correspondence itself is kept by hand, exactly like the
# ratifications it points at. Said out loud for the reason `real.rs`
# says the matching thing about `verbs/run.rs`'s abstention: so nobody
# reads this instrument as stronger than it is.
#
# TWO of the classes cite a ratification that is NOT in that ledger, and
# the two are homed differently rather than alike. `seat-4`
# (`crates/verbs/src/run.rs`) is in `real.rs` as well — inside the
# `Bounds` trait's OWN doc, above the `bounds_allowlist` module that
# holds the rest. `lb3` (`profile/src/path/arc_fillet.rs`) is not in
# `real.rs` at all: it is in that file's own module docs, beside the
# `fillet_select` rule it rests on. The axis is WHICH HOME, not
# in-or-out of one file.
#
# WHAT THIS FILE IS THE ONE HOME FOR — three properties of the
# INSTRUMENT, which no ledger entry states:
#
# 1. A MARKER IS PER STATEMENT, AND `…Enclosure` NAMES RIDE IT. WHY a
#    name ending in `Enclosure` is read exactly as one ending in `Bounds`
#    is DUAL-DESIGN DL4's argument; not restated here. What has no other
#    home is the consequence of putting both suffixes under one marker: a
#    marked statement's `CertifiedEnclosure` compound is covered by the
#    same marker as its `Bounds` one. The granularity is per STATEMENT
#    (a record), because a statement is what the marker walk reaches;
#    separating one bound from another inside a signature needs each
#    bound's own position, which the walk does not keep. That is the
#    settled cost and its residue, written at KNOWN GAP 6.
# 2. A CRATE THE RULE NAMES IS NOT A FILTER. The 2026-07-29 amendment
#    licenses `crates/bvh/` — C10 spatial-index driver code — to write
#    `T: Decide + Bounds`, and nothing here exempts the crate, so the
#    compound form is an unmarked site there like anywhere else. bvh
#    writes a bracket bound at exactly ONE site today and it is the SOLE
#    form (`bvh/src/aabb.rs`'s `from_points`) — the form this gate must
#    NOT fire on, watched instead by `sole-bounds.sh`'s markers. The
#    first bvh site writing the compound one owes a `driver` marker, and until then the red is what puts the
#    amendment's driver-code scope in front of whoever writes it. A
#    crate-wide exemption would exempt sites that do not exist yet.
#
#    THAT RED IS ANSWERED BY A MARKER, NOT A RATIFICATION: the construct
#    it lands on is one the 2026-07-29 amendment ALREADY ratified, so the
#    UNMARKED message's "ratify first" is already met there. `lib.sh`'s
#    warning applies at full strength (a false red "is a nudge toward the
#    allowlist rather than the fix"), and the disposition stands anyway.
# 3. THE DEFINITION SKIP IS EXACT TEXT AT ONE PATH, and the two halves
#    of that are held by two different guards. The PATH is the skip's
#    own anchor: the two `CertifiedBounds` definition lines are exempt
#    in `real.rs` and nowhere else, so the same definition written into
#    any other crate is an ordinary site and a moved `real.rs` reds
#    on arrival. The TEXT is `gate_exact_skip_subject`'s: it fires when
#    the file is still there and the lines are not, and when the file
#    itself is gone — a home the tree does not have is a red and not an
#    abstention (`lib.sh`, gate_exact_skip).
#
#    THE SKIP AND THE CHECK OVERLAP, and the overlap is worth knowing
#    rather than hiding: with the check in place, reverting the skip to
#    a name anchor no longer reds the self-test, because the check
#    refuses the same edit one step earlier. The skip stays exact text
#    because it is the more precise statement of what is exempted; that
#    guarantee is the check's. Why exact text and which repair is meant
#    is at that function. The two lines carry no marker: they are the
#    alias's definition, not a seam.
#
# WHAT THE MATCHER IS RUN OVER is `lib.sh`'s shared CODE-ONLY view, never
# the raw file. Comment text and string-literal bodies are blanked before
# the regex sees a line, so a trailing `// … Decide + Bounds …`, a
# one-line `/* … */`, and the spelling inside a `&str` are all invisible
# to it — each planted below as a must-NOT-fire case, because
# `\w*Bounds` makes this gate's false-positive surface grow with every
# alias in the tree and an unearned red is a nudge toward a marker
# rather than toward the fix. What that reader in turn cannot see is
# stated at `gate_rust_code` and is not restated here.
#
# IN ITS STATEMENT RECORD SHAPE, cut at `{`, `}` and `;` with whitespace
# collapsed, so a declaration or a signature arrives with its whole
# `where` clause as ONE record whatever the line breaks. That is what
# lets the multi-line block `rustfmt --edition 2021` converges on be read
# exactly as the single-line spelling it came from, and it is why the
# definition-skip patterns below carry no `{}`: a statement ends where
# the brace begins.
#
# WHAT THE MATCHER MATCHES, shaped by NAME rather than by a list of
# names and grouped by BOUND TARGET rather than by a punctuation mark. A
# record is a hit when either of two things holds in it:
#
#   A COMPOUND BOUND — one target (a type parameter, `Self`, or an
#   applied type such as `Sym<T>`) carrying an identifier that ends in
#   `Bounds` or `Enclosure` BESIDE at least one further bound term,
#   wherever in the record the two are written. `T: Decide + Bounds`,
#   `where T: Decide, T: Bounds` and `<T: Decide>(…) where T: Bounds`
#   are one obligation spelled three ways: the reader groups every
#   constraint written for a target in the record, so all three are the
#   same hit. `+` is a spelling and never was the rule; anchoring on it
#   is what left the other two silent (S158 / D102).
#
#   A TRAIT DECLARATION whose supertrait or `where` list names a
#   `…Bounds`/`…Enclosure` identifier AT ALL, sole or not. This is NOT a
#   case of the rule above and is not folded into it: what it catches is
#   a bracket door handed to a NAME, and `trait Bracket: CertifiedBounds`
#   hands over both doors with a single term. The uses of that name are
#   then invisible (KNOWN GAP 3), which is what the alias roster
#   registers.
#
# WHY NOT "A DECISION TRAIT BESIDE A BRACKET TRAIT", which is the rule
# the class is about: this gate has never known which traits decide and
# must not start keeping a list of them — the D1-sanctioned
# `impl<T: Bounds + KinkJacobian>` is planted below as must-FIRE and
# `KinkJacobian` is neither an evaluation nor a decision parameter. A
# SECOND bound term is exactly what the `+` spelling asserted, so a
# second bound term is what the grouping asks for.
#
# A SOLE bracket bound on a parameter does NOT fire, in a generic list
# or in a `where` clause, planted as a negative case both ways: a
# matcher that fired on it would red every certification file in
# geom-brep and geom.
#
# `Certifies` IS NOT A BRACKET DOOR, AND WRITING IT IS NEVER A HIT ON
# ITS OWN. `geom_core::Certifies` says a scalar certifies and grants no
# bracket read (`real.rs`), and its name ends in neither suffix, so
# `T: Certifies` and `T: Certifies + AtRestPolicy` are read as any
# bound without a bracket door is: not at all. Excluding a scalar costs
# no marker here. BESIDE a bracket door it is a second bound term like
# any other, and a deciding one (`Decide` is its supertrait):
# `T: Certifies + Bounds` and `T: Certifies + CertifiedBounds` fire, and
# a marked site's occurrence count takes them. A sole bracket door stays sole by
# not naming it: `T: CertifiedBounds` already keeps a dual out. Planted
# in both directions (`plant_certifies_without_a_bracket_door`,
# `plant_certifies_beside_bounds`,
# `plant_certifies_beside_certified_bounds`).
#
# A LIFETIME AND A RELAXED `?Trait` BOUND ARE NOT BOUND TERMS, and the
# two are read the same way for one reason: neither GRANTS a capability,
# so neither is the extra bound the scope rule calls the escape hatch.
# `'a` says how long the value lives and `?Sized` REMOVES an obligation
# rather than adding one, so `T: 'a + Bounds` and `T: ?Sized + Bounds`
# are SOLE bracket bounds and do not fire, while `?Sized + Decide +
# Bounds` does — the second term is `Decide`. Planted in both
# directions; before this rule the two were read oppositely, `?Sized`
# counting as a term and a lifetime not.
#
# THE MATCHER IS A READER AND NOT A REGEX, because it has to skip a
# trait's own generic list, tell `Sym<T>`'s bound from `T`'s, and follow
# bracket depth to know which `,` ends a list — none of which an ERE can
# nest. What it reads is at `gate_bound_reader` below.
#
# The NAME shape is what keeps the matcher from going blind on the next
# alias written: any `…Bounds` IDENTIFIER fires, not only a trait
# (`TangentSpanBounds`, `FaceCutBounds`, `FaceBounds` exist and would),
# and a false positive is answered by a ratification line, never by
# narrowing back to a list.
#
# THE GAP NUMBERS ARE STABLE IDS, not a sequence: a gap that closes
# keeps its number for whatever remains of it, and a retired one leaves
# a hole rather than renumbering its neighbours. There is no KNOWN GAP 5
# and there will not be one; nothing is missing from the register.
#
# KNOWN GAP 1, NARROWED TO THE RECORD BOUNDARY. A bound broken across
# LINES is read: a record is a statement, so `T: Bounds` ending one line
# and `+ Foo` beginning the next arrive together. What is still
# invisible is a bound assembled across two STATEMENTS, because nothing
# here carries a target from one record into the next —
#
#     impl<T: Decide> Carrier<T> {
#         fn read(&self) where T: Bounds { … }
#     }
#
# is two records, one term each, and neither is compound on its own.
# Closing that needs a scope, which is a parser and not a grep.
#
# KNOWN GAP 2, and the ONE sanctioned use of it (D1, 2026-08-19):
# an EQUIVALENT bound spelled through a supertrait obligation is
# invisible too. `geom-core/src/dual.rs` writes, in the multi-line
# `where` spelling rustfmt converges on and rendered here on one line,
#
#     impl<T, D> Bounds for Dual<T, D> where Self: SpanLocate<Value = T>, T: Bounds
#
# and, because `impl<T: KinkJacobian, D: Tangent<T>> Real for Dual<T, D>`,
# that is semantically `impl<T: Bounds + KinkJacobian> Bounds for Dual<T>`
# at each tangent `D` — a
# compound bound carrying no marker. Written in the
# equivalent form it FIRES (planted below, so the evasion is a pinned
# fact rather than a claim). On the RULE's own words the impl is fine:
# `KinkJacobian` is neither an evaluation nor a decision parameter, so
# the pairing this gate exists to catch — a parameter that DECIDES and
# has also been handed bracket extraction — is not what is written
# there. So this is the sanctioned spelling of that one impl, declared
# here rather than left to read as "satisfied by construction": it is
# satisfied by the RULE, and it evades the GREP. A second use of the
# supertrait spelling to dodge this gate is a violation; ratify it
# first, exactly as a marked site would be.
#
# KNOWN GAP 3, AND THE USES STAY OPEN: a compound bound given a NAME is
# invisible at its USE sites. arc_fillet.rs declares
# `trait ArcCarrierScalar: Decide + Bounds`; the DECLARATION is a site and
# carries its `lb3` marker, while the uses of the name in
# profile/src/path/{family,program}.rs (grep it; the count moves with the
# files) are not visible to any grep, and the name is re-exported as far
# as pncad. Every one of those uses is `T: ArcCarrierScalar` — CHARACTER
# FOR CHARACTER the sole bracket bound `plant_sole_bracket_bounds` below
# pins as must-NOT-fire — so no WIDENING of the matcher above reaches
# them: it would red geom-brep/src/ssi/enclose.rs, geom/src/net.rs and
# both geom nurbs files on the same construct.
#
# WHAT DOES REACH THEM, AND IT IS NOT A NAME-RESOLVING PASS. A matcher
# keyed on the ROSTER's own name list separates the two perfectly, with
# no resolution and no second pass — the roster is exactly the ratified
# list of names, so the fact it needs is already recorded here:
#
#     gate_grep -E "[A-Za-z0-9_][[:space:]]*:[[:space:]]*(ArcCarrierScalar)\b\
#                  |\+[[:space:]]*(ArcCarrierScalar)\b"
#
# It PASSES `plant_sole_bracket_bounds` and its output on this tree is
# family.rs and program.rs and nothing else. So FOR `ArcCarrierScalar`
# THE ONLY CLOSE AVAILABLE IS THE ONE S63 FORBIDS — redding those two
# files' uses and marking each, the cry-wolf-then-allowlist outcome
# recorded at linalg/mat.rs — and NOT "no instrument of this kind can
# see the sites". Read the narrow claim, not the wide one: an earlier
# draft of this paragraph wrote the wide one while the roster three
# screens down was the counterexample to it.
#
# IT IS NARROW PER NAME, AND THE OTHER ROSTERED NAME IS THE
# COUNTEREXAMPLE. `scripts/gates/evalscalar-allowlist.sh` IS this
# matcher, keyed on `EvalScalar` with `eval/{mod,parts}.rs` as its
# allowlist, and it is green: that name's uses inside `crates/*/src`
# are confined to the seam its declaration's doc names, so the matcher
# costs nothing there. What decides is the name's POPULATION, not the
# instrument. Neither gate reaches past `crates/*/src`: `EvalScalar` is
# re-exported at crates/editor-core/src/lib.rs:117 and the integration
# suites bind `T: editor_core::EvalScalar` in crates/editor-core/tests/,
# which is outside the source view both gates read.
#
# A SECOND-ORDER CHAIN IS INVISIBLE TO BOTH THE SCAN AND THE CENSUS.
# `trait B: ArcCarrierScalar` names no `…Bounds`/`…Enclosure`
# identifier, so it is no scan hit and no declaration the census reads —
# a rostered name can be aliased again, and the second name is on no
# roster and reds nowhere. Unchanged here, and stated rather than left
# to be found.
#
# THE INVISIBILITY OF THE SITES TO *THIS* MATCHER IS MEASURED RATHER
# THAN ASSERTED. The fixture `plant_alias_uses_invisible` plants the
# declaration in its rostered home and the three use shapes family.rs
# actually writes, unmarked, and requires this gate
# to PASS. That case reds the day the matcher is keyed on the roster's
# names, which is the day this paragraph has to be rewritten.
#
# WHAT STANDS IN ITS PLACE is the ALIAS ROSTER below, which checks the
# PREMISE the gap rests on instead of the uses it cannot reach. Read it
# there. S124 / D68 — NOT discharged by changing what the alias is bound
# to.
#
# KNOWN GAP 4, NARROWED TO A SPELLING THIS READER CANNOT PARSE. An alias
# NOT named `…Bounds` is invisible at its USES (`Decide + Bracket` says
# nothing about brackets), so the only possible defence is catching the
# DECLARATION -- and the declaration is now read whatever its line
# breaks, including the multi-line `where` block `rustfmt --edition 2021`
# converges on, which is where the caught single-line spelling comes to
# rest. That is what a record being a STATEMENT buys, and it is planted
# in both directions: `plant_rustfmt_where_block` fires, and
# `plant_alias_declaration_rustfmt_block` PASSES, which is the census
# saying it can still see a rostered name after the formatter has been
# over it.
#
# WHAT STAYS OPEN is a declaration whose NAME is not in the text:
#
#     macro_rules! carrier {
#         ($n:ident) => { pub trait $n: Decide + Bounds {} };
#     }
#     carrier!(ArcCarrierScalar);
#
# There is no `trait <name>` token to read, so the declaration test finds
# nothing and an alias is minted with the census silent -- which is why
# that is the shape `plant_alias_declaration_gone_silent` plants. Closing
# it means expanding macros, which is a compiler and not a grep. Nothing
# here is a mitigation and nothing may be written as one: a claimed
# mitigation is worse than a disclosed hole, because it tells the next
# author the door is shut.
#
# KNOWN GAP 6, NARROWED TO WHAT A PER-STATEMENT MARKER CANNOT SEE. Every
# marker answers for one RECORD, while a record is a STATEMENT and a
# statement holds more than one bound: `fn f<T: Decide + Bounds, U:
# Decide + CertifiedBounds>` is one record and two bounds, and its one
# marker covers both. So a second bound written into a signature that
# already carries a marked one rides that marker's ruling in silence --
# the ride-along a per-file count used to catch at file grain, now caught
# at every new STATEMENT (an unmarked one reds) and missed only inside an
# old one. Planted as `plant_second_bound_on_one_record`, which PASSES.
#
# THE OK LINE COUNTS OCCURRENCES BESIDE SITES, and the difference is
# stated rather than left to surprise: the reading is the number of
# `…Bounds`/`…Enclosure` doors standing in a COMPOUND GROUP on a record,
# or ONE where the record is caught only as a trait declaration —
# `gate_bound_reader`'s `count` mode, the matcher's own reading — so
# `T: Decide + Bounds + CertifiedEnclosure` is ONE site and TWO
# occurrences. It is a reading and not a budget, and nothing reds on it.
#
# What a marker cannot see either is the SUBSTITUTION — one ratified
# bound replaced by an unrelated one in the same statement, under the
# same marker — and item 1's `CertifiedEnclosure` ride-along arriving in
# PLACE of a `Bounds` compound rather than beside it. Separating those
# needs a marker per bound, which needs each bound's own position, which
# the marker walk does not keep. The same class on the sibling list is
# `interval-square-allowlist.sh`'s KNOWN GAP 4, and it is not closed
# there.
#
# KNOWN GAP 7, AND IT IS WHAT KEYING ON THE BOUND TARGET COSTS. The
# reader groups the terms written FOR A TARGET, so a bracket door that
# stands on no target is not read at all -- and neither is one the
# statement cutter has already put in the next record. Every spelling
# below fired on the `+` regex and is silent here. The direction is
# BLIND, not cry-wolf: nothing new reds, and what is lost is a red that
# used to land.
#
#     fn f(b: Box<dyn Decide + Bounds>)       the door is inside a TYPE
#     fn f() -> impl Decide + Bounds          and not on a bound target;
#     type S = dyn Decide + Bounds;           `S` names a type, not a
#     trait S = Decide + Bounds;              parameter handed one
#
#     fn f<'a, T: 'a + Bounds>(..)            a lifetime is not a bound
#     fn f<T: Bounds + 'static>(..)           term, so these read SOLE
#
#     trait Arr<T: Array<[u8; 4]>>: Bounds    `lib.sh`'s statement cutter
#     where T: Decide + Fn() -> [u8; 4]       is bracket-blind at `;`: the
#                + Bounds                     record ends inside the
#                                             `[..]`, and what carries
#                                             the door is a second record
#                                             with no target and no
#                                             `trait` token in it
#
# THE FIRST THREE ARE IN THE RULE'S CLASS -- a value that decides and
# reads brackets, handed over as a `dyn`/`impl` type or given a name --
# so this is a hole and not a definitional exclusion; the fourth is the
# same thing spelled with a nightly feature this tree does not use.
# THE ARGUMENT POSITION STILL FIRES: `fn f(x: impl Decide + Bounds)` is
# a bound on the target `x` and is a hit; `-> impl Decide + Bounds` is
# not.
#
# THE POPULATION IS ZERO TODAY. This is the check -- one ERE, written on
# ONE LINE because a continuation inside the quoted string would put the
# next line's indent INTO an alternative. It fires on every spelling
# above, does NOT fire on the argument position, and finds nothing in
# `crates/*/src`:
#     grep -rnE "(\bdyn\b|->[[:space:]]*impl\b|\btype\b[^;=]*=|\btrait\b[^;{]*=)[^;{}]*\+[^;{}]*[A-Za-z0-9_]*(Bounds|Enclosure)([^A-Za-z0-9_]|$)|'[A-Za-z0-9_]+[[:space:]]*\+[^;{}]*[A-Za-z0-9_]*(Bounds|Enclosure)([^A-Za-z0-9_]|$)|[A-Za-z0-9_]*(Bounds|Enclosure)[[:space:]]*\+[[:space:]]*'|[<[][^]<>]*[;{][^]<>]*[]>][^;{]*[A-Za-z0-9_]*(Bounds|Enclosure)" --include=*.rs crates/*/src
#
# A TARGET THAT IS A PROJECTION is read where one record holds both
# halves: `T::Value: Bounds` beside a `T` bound by anything else counts
# as `T` bound by both (`plant_value_channel_bracket`). TWO SPELLINGS OF
# IT STAY UNREAD, each because its halves are two records. An impl whose
# header binds `V: Decide` and whose method says `where V: Bounds`, as a
# `BracketHalf`'s `run` can; joining a method to its impl is a scope and
# not a statement. And a function whose argument is a destructuring
# pattern, since the pattern's `{` ends the record before its `where`:
# take the struct whole and destructure it in the body.
#
# WIDENING THE READER TO CATCH THEM IS A NEW UNIT, not a fix withheld:
# a door inside a type expression asks what a VALUE is, which is a
# different question from what a parameter was handed, and the cutter's
# `;` blindness is `lib.sh`'s -- the shared view every gate reads, so it
# moves for all of them or for none. Nothing here is a mitigation.
#
# KNOWN GAP 8 IS WHAT ONE PATH SHAPE COSTS THIS GATE. The shape is
# `…/boxes.rs:12:x.rs`, a path spelling a `:LINE:` of its own; that it
# is unresolvable at ANY reader of a `FILE:LINE:TEXT` record, and that
# the reading takes the shorter path, is registered once at `lib.sh`'s
# §"THE COLUMNS OF A RECORD" and is not re-argued here. Everything this
# gate decides about a record — the site's file and line, and both halves
# of the reader's split — goes through that reading, so the cost lands in
# two places, neither of them a site going quiet:
#
#   * THE SITE IS PLACED IN THE WRONG FILE. `…/boxes.rs:12:x.rs` reads as
#     `…/boxes.rs` at line 12, so the marker walk reads `boxes.rs` there:
#     the red names `boxes.rs` rather than the file that gained the
#     bound, and a marker standing at that line of `boxes.rs` covers it.
#   * THE WALK READS A TAIL OF THE PATH AS CODE, because the text half
#     starts after the shorter split: `x.rs:5: …` is handed to the bound
#     reader with `x` and `rs` in it. A cry-wolf, and it needs the path
#     to end in a `…Bounds`/`…Enclosure` name to reach a verdict.
#
# POPULATION ZERO, and narrower than the plain colon path this file
# plants in both directions (`plant_colon_path_beside_entry`,
# `plant_colon_path_sole_bound`, `plant_colon_path_compound_bound`):
# those are read exactly, this one needs a path that spells a line
# number between two colons.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

DEFINITION_HOME=crates/geom-core/src/real.rs
DEFINITION_TRAIT='pub trait CertifiedBounds: Bounds + CertifiedEnclosure {}'
DEFINITION_IMPL='impl<T: Bounds + CertifiedEnclosure> CertifiedBounds for T {}'

# THE SKIP IS `lib.sh`'s, DECLARED AND NEVER SPELLED. The two definition
# lines are skipped as EXACT TEXT, which is deliberate -- a skip keyed on
# the name would exempt the alias being GIVEN `Decide` -- but exact text
# is brittle in the other direction: a reformat, a rename or a retirement
# makes the skip stop matching, and the tempting repairs are both wrong
# (widen the skip back to a name; allowlist real.rs). So the gate proves
# its own assumption instead of discovering it as a confusing red on the
# file that defines the rule, and `--repair` says which repair is meant.
#
# The anchored filter is derived from the two plain lines above through
# the same statement view the scan reads, so the trailing `{}` the cut
# drops and the `+` a pattern would read as a repeat are the reader's
# business and not a hand-escaped twin's. ONE declaration serves both
# readers of these lines -- the scan and the alias census, which sees the
# records only after `gate_exact_skip_filter` has taken them out.
gate_exact_skip --statements \
  --subject 'the CertifiedBounds definition lines this gate skips by exact text are' \
  --repair "The alias may have been reformatted, renamed, retired -- or GIVEN a decision bound, which would make every sole \`T: CertifiedBounds\` in the tree a decide-and-bracket parameter. Re-derive the two skip patterns against what real.rs now says; do NOT widen them to a name and do NOT allowlist real.rs" \
  "$DEFINITION_HOME" "$DEFINITION_TRAIT" "$DEFINITION_IMPL"

BOUNDS_MARKERS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/site_markers.py"

# THE CLASSES, one per RULING a marker may cite: the class word, then the
# ruling's name at its own home, which is what the gate prints beside a
# class it does not know. A class is a ratification and not a site, so
# this list grows when a seam is RATIFIED (an entry in `real.rs`'s
# `bounds_allowlist`, or the home the ruling names), never when a site is
# written. A marker's REASON names the ruling's label or PR as the site
# rests on it, and what the site reads; nothing here checks that it does.
#
# `unledgered` is the one class that names no ratification: a site argued
# at its own doc whose ledger row is OWED (SolidSeparation's impl, argued
# as inheritance from Separation). It is a class so the debt is written
# where the site is; it is not a door for a new site.
BOUNDS_CLASSES=(
  "driver 2026-07-29 (M5 PR 8), the driver amendment"
  "quadrature M5 PR 11, the certified-quadrature plumbing"
  "blend M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery"
  "rung3 M6-2, the SSI rung-3 certificate"
  "limbs C2 2026-10-24 (PR 5652), the analytic limbs for every carrier kind, and the C2 precedent (C7) of 2026-11-29"
  "edge-lane M7-8, the declare-and-check edge lane, and its precedents (PR 6532, 2026-11-12)"
  "lane-split M7-8's 2026-09-02 amendment, the lane split as a BOUND; 2026-10-25 (PR 5689) the edge door split; 2026-12-02 (PR 8020) the storing door"
  "within-band PR 7898 (2026-11-30), the within-band reader, and PR 8924 (2026-12-11)"
  "certify-half 2026-12-03 (PR 8100), the certify half (geom-core README DL5.3)"
  "chart-region M9-2 PR-1, the chart-region overlap predicate"
  "checks 2026-08-29, the advisory-check registry"
  "at-rest 2026-09-02, the certified at-rest validator"
  "seat-4 SEAT-4, in the Bounds trait's own doc"
  "lb3 LIB-G2's LB3 (ruled 2026-08-08), in profile/src/path/arc_fillet.rs's module docs"
  "unledgered argued at the site's own doc; its row in real.rs's bounds_allowlist is OWED"
)

BOUNDS_RULES=(UNMARKED CLASS STALE)

bounds_rule_message() {
  case "$1" in
    UNMARKED) printf '%s' "a compound Bounds/Enclosure bound with no '// bounds: CLASS — REASON' marker on its line or above it in its statement. The bound needs a ratification first -- see geom-core/src/real.rs (Bounds scope rule): brackets never decide, and what an entry shows is that the bracket READ is necessary and decides nothing. Then mark the site with the ruling's class (BOUNDS_CLASSES) and a reason naming the ruling and what the site reads; a site that reads no bracket and carries the bound to call one that does says so. Do not mark a site to make this green" ;;
    CLASS) printf '%s' "a '// bounds:' marker's class is not a ruling this gate knows (BOUNDS_CLASSES), its reason is empty, or it does not parse as 'CLASS — REASON'. A new class is a new ratification: it lands with its ledger entry" ;;
    STALE) printf '%s' "a '// bounds:' marker no site's walk reaches: its bound went sole, went, or moved out of the statement the marker heads. Remove it in the change that moved its site, or move it into the statement it is about" ;;
  esac
}

# THE SITES, one per record the matcher kept, over the scan's own records
# on stdin, tab-separated as `site_markers.py` reads them: the file, the
# line the record starts at, the record's first word and `1` -- the walk
# starts at the record's FIRST line, the one a signature's `fn`, `impl`
# or attribute stands on, because a walk started at the bound itself
# would stop at that `fn` line before reaching a marker above it -- then
# the payload (the record's occurrence count, which the OK line sums) and
# last the record's text. The counts are the reader's `count` mode over
# the same records, one line each, in order.
bounds_sites() {
  local records=$1 counts
  counts=$(printf '%s\n' "$records" | gate_grep -v '^$' | gate_bound_reader count)
  paste <(printf '%s\n' "$counts") <(printf '%s\n' "$records" | gate_grep -v '^$') |
    gate_record_awk '
      {
        n = $0; sub(/\t.*/, "", n)
        rec = $0; sub(/^[^\t]*\t/, "", rec)
        if (!gate_record_split(rec)) next
        t = GR_TEXT; gsub(/\t/, " ", t)
        if (!match(t, /[A-Za-z_][A-Za-z0-9_]*/)) next
        print GR_FILE "\t" GR_LINE "\t" substr(t, RSTART, RLENGTH) "\t1\t" n "\t" t
      }'
}

# THE ALIAS ROSTER, AND IT IS NOT AN ALLOWLIST — BUT IT IS NOT INERT
# EITHER. Read the two apart before adding to either. A MARKER above
# answers for its site; a roster entry marks no site and exempts nothing
# from anything the matcher does. What it DOES do is make
# the CENSUS below green for the name it lists, and that is an exemption
# surface for the check it ships with: the cheap way to green a new alias
# is a new roster line, which is exactly the edit
# `plant_new_alias_marked` plants. So an entry earns its place
# by naming the ratification that licensed the name — it registers a
# trait DECLARATION that hands a `…Bounds`/`…Enclosure` door to a NAME,
# and it says one thing: this name exists, every USE of it is a bound
# this matcher cannot read (KNOWN GAP 3), and here is what licensed it.
# The blind spot is the NAME, not the file, so the register of blind
# spots is keyed by name.
#
# IT DOES NOT MAKE THE USES VISIBLE and nothing here should be read as
# claiming it does — that is D68's answer, not a step toward one. What it
# checks is the PREMISE the gap rests on, and there are two halves:
#
#   THE POPULATION IS CLOSED. A second alias declared anywhere under
#   crates/*/src fires here, INCLUDING one whose declaration carries a
#   marker — where the marker check is silent, and where the new name's
#   uses would otherwise spread `pub` through the tree with nothing
#   anywhere recording that they exist. A marker answers for its
#   statement; what it cannot answer for is every later use of the name
#   that statement mints. What neither reads is a bound SWAPPED for
#   another inside a marked statement (KNOWN GAP 6).
#
#   THE MITIGATION IS PROVED RATHER THAN ASSUMED. GAP 3's only defence is
#   that the declaration is written in a spelling this matcher catches and
#   carries its marker. Line breaks no longer take that defence away
#   — a record is a statement — so what does is a spelling with no
#   `trait <name>` token in it at all, the macro-pasted name of GAP 4.
#   Write `ArcCarrierScalar`'s declaration that way and the defence is
#   gone with the roster entry still in place, the uses still spreading and
#   nothing red anywhere. The census reds instead, and names what was
#   lost.
#
# AN ENTRY WHOSE FILE IS NOT IN THE TREE IS REPORTED, and it used to be
# skipped. The skip was argued as a disposition — an alias that MOVES is
# loud through the SCAN by the other route, and one that is RETIRED
# "leaves in the change that retires it" — but nothing checked that
# second half, so the roster could accumulate dead decoration while this
# header asserted it could not: an entry naming a path that never existed
# left the gate green, on the live tree and in the self-test. The real
# reason the skip was there is smaller and is worth writing down, because
# it is the shape this file exists to catch: `gate_plant_clean` never
# wrote `arc_fillet.rs`, so without the skip EVERY fixture red on the
# roster entry and the clean case failed first. The fixture was
# load-bearing for the argument, not the other way round. The clean
# fixture below now plants the rostered declaration, which is what makes
# the check runnable, and the retirement case is planted as
# `plant_roster_file_gone`.
#
# `CertifiedBounds` IS DELIBERATELY NOT HERE. Its two definition lines are
# dropped by the anchored skip declared above, whose subject check
# already watches the same property for it — by exact text, in its own
# file. A second watcher would be a second thing to keep in step.
BOUNDS_ALIAS_ROSTER=(
  # LIB-G2's LB3 (ruled 2026-08-08), homed in the file's own module docs —
  # the same ratification the declaration's `lb3` marker cites. The uses
  # are in profile/src/path/{family,program}.rs; they are S124 / D68, and
  # they are unchecked.
  'crates/profile/src/path/arc_fillet.rs ArcCarrierScalar'
  # 2026-07-29 (M5 PR 8), the driver amendment — the same ratification
  # the declaration's `driver` marker cites, and the declaration's own doc
  # names it. The name is confined to `eval/mod.rs` and `eval/parts.rs`
  # by that doc, and a SIBLING GATE checks that: `evalscalar-allowlist.sh`
  # is the name-keyed matcher KNOWN GAP 3 declines for
  # `ArcCarrierScalar`, run over this one name with those two files as
  # its allowlist. So these uses are checked and `ArcCarrierScalar`'s
  # are not — inside `crates/*/src`; the name is re-exported at
  # crates/editor-core/src/lib.rs:117 and bound in
  # crates/editor-core/tests/, which is outside both gates' view.
  'crates/editor-core/src/eval/mod.rs EvalScalar'
  # SEAT-4, in the `Bounds` trait's own doc — the same ratification the
  # declaration's `seat-4` marker cites. The name exists so the five run doors
  # (one per verb payload type) spell their one bound set once; its uses
  # are those five `impl` headers in run.rs, and they are unchecked.
  'crates/verbs/src/run.rs DoorScalar'
)

# THE READER — the whole matcher, the count, and the census's name list,
# in one function because they are three questions about one reading of a
# record. Splitting them is what let the trait-declaration half carry a
# generic-list skip the scan half did not.
#
# TWO TESTS OVER ONE RECORD, stated at the header: a TRAIT DECLARATION
# naming a bracket door, and a COMPOUND BOUND grouped by target. Neither
# subsumes the other — a sole supertrait is a declaration and not a
# compound bound, and `where T: Decide, T: Bounds` is a compound bound
# and no declaration — so a record fires if either holds and the count
# takes the compound reading where there is one.
#
# A `:` INSIDE THE TRAIT'S OWN GENERIC LIST IS NOT A SUPERTRAIT COLON.
# `pub trait ArrivalSpec<T: CertifiedBounds>` is a SOLE bracket bound on
# a type parameter — the construct `plant_sole_bracket_bounds` pins as
# must-NOT-fire, and outside this gate's class — so the balanced `<…>`
# after the name is skipped before the colon is looked for. That skip is
# why this is an awk reader and not one more alternative in the regex
# beside it: bracket nesting is not expressible in an ERE, and the
# depth-2 spelling (`trait Carrier<T: CertifiedBounds, P: ControlPoint<T>>`)
# is the one an approximation gets wrong.
#
# THE TEST AFTER THE SKIP IS THE REGEX IT REPLACED: from the name (or
# from the end of the generic list), a `:` reached without crossing `;`
# or `{`, then a `…Bounds`/`…Enclosure` identifier reached the same way.
#
# THE `;`/`{` STOP IS NOT WHAT DECIDES THOSE CASES, because the RECORD
# is already cut there. `match()` takes the FIRST `trait` token on a
# record, but two declarations cannot share one record — `{` and `}` cut
# it — so `trait A<T: Foo> {} trait B: Bounds {}` arrives as two records
# and `trait B: Bounds` FIRES on its own. And `;` cuts a record whatever
# brackets it is inside, so `trait Arr<T: Array<[u8; 4]>>: Bounds {}`
# arrives as `pub trait Arr<T: Array<[u8` and `4]>>: Bounds`, the second
# of which has no `trait` token: nothing fires, and the reader is BLIND
# here rather than wider than the regex it replaced. That is KNOWN GAP 7,
# where the shape is registered with its zero population; it is not a
# property of this test and cannot be fixed at this test.
#
# MODE `records` emits the matching FILE:LINE:TEXT record, which is what
# the scan wants (each one a site); `names` emits `PATH NAME` for a
# DECLARATION, which is what the alias census wants; `count` emits the
# record's occurrence count, which the OK line sums.
# Two readers would drift, and the drift is silent in whichever half
# nothing plants — the census carried the generic-list skip while the
# scan did not, and a count keyed on its own regex would take a bound
# the matcher stopped calling one.
gate_bound_reader() {
  gate_record_awk -v MODE="$1" '
    # Where the file column ends is `gate_record_split`, which
    # `gate_record_awk` prepends to this program; the constant it reads
    # reaches it through ENVIRON rather than `-v`, since a `-v`
    # assignment is read for escape sequences before it is a regex.
    # (No apostrophe may appear in this program, which is itself
    # single-quoted.)
    BEGIN { Q = sprintf("%c", 39) }
    # A BRACKET DOOR IS NAMED, NOT LISTED — the property the header
    # states: any identifier ending in `Bounds` or `Enclosure`, so an
    # alias nobody has written yet is already covered.
    function bracket(t) { return t ~ /(Bounds|Enclosure)$/ }
    # NOT TRAIT TERMS, AND A NEW EXPRESSION STARTS AFTER EACH. `impl`/
    # `dyn` introduce one, `mut`/`ref`/`const`/`static` qualify a type,
    # `for` opens an HRTB, `where` opens the clause list; counting any of
    # them as a second bound would make `x: impl Bounds` — a SOLE bracket
    # bound — read as compound, and letting one sit INSIDE a bound target
    # would make two clauses of one `where` list two different targets.
    function skipword(t) {
      return t == "impl" || t == "dyn" || t == "for" || t == "where" ||
             t == "as" || t == "mut" || t == "ref" || t == "move" ||
             t == "const" || t == "static" || t == "pub" || t == "crate" ||
             t == "super" || t == "self" || t == "fn" || t == "let" ||
             t == "type" || t == "struct" || t == "enum" || t == "trait" ||
             t == "union" || t == "unsafe" || t == "extern" || t == "in" ||
             t == "use" || t == "mod" || t == "return" || t == "match"
    }
    {
      # THE SPLIT IS THE FIRST `:LINE:`, ON BOTH SIDES OF IT. The path
      # half and the text half are one reading of one record, so they
      # come out of one call: a path carrying a `:` of its own — legal
      # here and in git — keeps that colon in the PATH and out of the
      # TEXT. Stripping the text half by a pattern that reads the column
      # as "everything before the first colon" instead matches nothing
      # in such a record, leaves the path standing in the text, and the
      # walk below then reads the PATH as code: `a:Bounds.rs` arrives as
      # a target `a` keyed with `Bounds` and `rs` beside it, which is a
      # compound bound on a file that writes a sole one.
      if (gate_record_split($0)) { path = GR_FILE; line = GR_TEXT }
      else { path = $0; line = $0 }
      # --- the trait DECLARATION, which is not the grouping question ---
      isdecl = 0; name = ""
      if (match(line, /(^|[^A-Za-z0-9_])trait[ \t]+[A-Za-z_][A-Za-z0-9_]*/)) {
        name = substr(line, RSTART, RLENGTH); sub(/^.*trait[ \t]+/, "", name)
        rest = substr(line, RSTART + RLENGTH)
        sub(/^[ \t]*/, "", rest)
        ok = 1
        if (substr(rest, 1, 1) == "<") {
          d = 0; i = 1; n = length(rest)
          while (i <= n) {
            c = substr(rest, i, 1)
            # `->` IS AN ARROW, NOT A CLOSER. A parameter bounded by an
            # `Fn(..) -> ..` closes the list one bracket early otherwise,
            # and the tail it hands back carries the REAL parameters
            # colons — which is the false positive this reader exists to
            # refuse. Taken as two characters, which is the one thing a
            # depth counter can do that a nesting-blind ERE cannot.
            if (c == "-" && substr(rest, i + 1, 1) == ">") { i += 2; continue }
            if (c == "<") d++
            else if (c == ">") { d--; if (d == 0) break }
            i++
          }
          if (d != 0) ok = 0
          else rest = substr(rest, i + 1)
        }
        if (ok && rest ~ /^[^;{]*:[^;{]*[A-Za-z0-9_]*(Bounds|Enclosure)([^A-Za-z0-9_]|$)/)
          isdecl = 1
      }
      # --- the bound groups, keyed by TARGET ---
      # One walk over the record, tracking bracket depth so that a term
      # inside a type argument (`ControlPoint<T>`) is not a bound on the
      # target and the closer that ends the list is the one at ITS depth.
      # `key` is the TYPE EXPRESSION a `:` was reached from — a type
      # parameter, `Self`, the trait being declared, or an applied type
      # like `geom_core::Sym<T>` — and every list written for that same
      # expression in this record adds to the same group, which is what
      # makes `T: A, T: B` and a generic list plus a `where` clause one
      # bound. THE WHOLE EXPRESSION AND NOT ITS LAST IDENTIFIER: three
      # `where` clauses in this tree bound `Sym<T>` and `T` in one
      # record, and keying on the trailing identifier reads a decision
      # bound on the WRAPPER as a decision bound on the parameter the
      # next clause hands brackets to. `cs[d]` is where the expression
      # at this depth began; a closed `<…>` does not end it.
      split("", brk); split("", oth); split("", cs); split("", fresh)
      n = length(line); i = 1; d = 0; key = ""; kd = -1; inret = 0
      cs[0] = 1; fresh[0] = 1
      while (i <= n) {
        c = substr(line, i, 1)
        if (c == "-" && substr(line, i + 1, 1) == ">") {
          # An `Fn(..) -> R` return type is not a bound on the target;
          # the next `+` at the list depth ends it.
          if (key != "" && d == kd) inret = 1
          i += 2; continue
        }
        # NEITHER A LIFETIME NOR A RELAXED BOUND IS A BOUND TERM, and
        # the two are dropped by the same rule: neither GRANTS a
        # capability, so neither is the extra bound real.rs calls the
        # escape hatch. A lifetime says how long the value lives;
        # ?Sized REMOVES an obligation. A parameter carrying one of
        # those beside a bracket door is therefore a SOLE bracket
        # bound, while ?Sized + Decide + Bounds fires -- on Decide.
        # (No apostrophe below: this program is in single quotes.)
        if (c == Q) {                    # a lifetime: the tick and its name
          i++
          while (i <= n && substr(line, i, 1) ~ /[A-Za-z0-9_]/) i++
          continue
        }
        if (c == "?") {                  # a relaxed bound: `?` and its trait
          i++
          while (i <= n && substr(line, i, 1) ~ /[ \t]/) i++
          while (i <= n && substr(line, i, 1) ~ /[A-Za-z0-9_]/) i++
          continue
        }
        if (c ~ /[A-Za-z_]/) {
          j = i
          while (j <= n && substr(line, j, 1) ~ /[A-Za-z0-9_]/) j++
          tok = substr(line, i, j - i)
          if (skipword(tok)) fresh[d] = 1
          else if (fresh[d] == 1) { cs[d] = i; fresh[d] = 0 }
          i = j
          # A PATH PREFIX IS NOT THE TRAIT. `geom_core::CertifiedBounds`
          # is one term and it is the LAST segment that names it — while
          # the expression it belongs to starts at the first segment.
          if (substr(line, i, 2) == "::") { i += 2; continue }
          if (key != "" && d == kd && inret == 0 && !skipword(tok)) {
            if (bracket(tok)) brk[key]++; else oth[key]++
          }
          continue
        }
        if (c == ":") {
          if (substr(line, i + 1, 1) == ":") { i += 2; continue }
          key = substr(line, cs[d], i - cs[d]); gsub(/[ \t]/, "", key)
          kd = d; inret = 0; fresh[d] = 1; i++; continue
        }
        if (c == "<" || c == "(" || c == "[") { d++; cs[d] = i + 1; fresh[d] = 1; i++; continue }
        if (c == ">" || c == ")" || c == "]") {
          d--
          if (d < 0) { d = 0; fresh[0] = 1 }
          if (key != "" && d < kd) key = ""
          # A CLOSED `<…>` ENDS THE EXPRESSION ONLY IF NOTHING IS BOUND
          # TO IT. `geom_core::Sym<T>:` continues through its own
          # brackets; the `>` of a generic PARAMETER list, or the `)` of
          # an argument list, hands back a position where the next name
          # is a new target.
          k = i + 1
          while (substr(line, k, 1) == " ") k++
          if (!(substr(line, k, 1) == ":" && substr(line, k + 1, 1) != ":"))
            fresh[d] = 1
          i++; continue
        }
        if (c == "," || c == "=") {
          if (key != "" && d == kd) key = ""
          fresh[d] = 1; i++; continue
        }
        if (c == ";" || c == "{" || c == "}") { key = ""; fresh[d] = 1; i++; continue }
        if (c == "+") { inret = 0; fresh[d] = 1; i++; continue }
        i++
      }
      # THE COUNT IS BRACKET DOORS INSIDE A COMPOUND GROUP, which is what
      # a `+`-adjacency count read before this reader existed, and what
      # KNOWN GAP 6 counts: `T: Decide + Bounds + CertifiedEnclosure` is
      # one parameter and TWO occurrences.
      cnt = 0
      for (k in brk)
        if (brk[k] > 0 && brk[k] + oth[k] >= 2) cnt += brk[k]
        else if (brk[k] > 0 && k ~ /::Value$/) {
          # a scalar that decides, its value channel bracketed beside it
          own = k; sub(/::Value$/, "", own)
          if (oth[own] > 0) cnt += brk[k]
        }
      if (cnt == 0 && isdecl == 0) next
      if (MODE == "names") { if (isdecl) print path " " name; next }
      if (MODE == "count") { print (cnt > 0 ? cnt : 1); next }
      print $0
    }
  '
}

# THE MATCHER, over `lib.sh`'s shared CODE-ONLY view on stdin: ONE
# reader, which asks both of the header's questions about each record it
# is handed, and the definition skip after it.
#
# THE PREFILTER IS EXACT, not a heuristic: both questions need the token
# `Bounds` or `Enclosure` in the record, so the reader — the expensive
# half, an awk walk per record — only ever sees records that carry one.
gate_matcher() {
  gate_grep -E 'Bounds|Enclosure' | gate_bound_reader records | gate_exact_skip_filter
}

# The census. It runs AFTER the marker check, and the order is the
# argument: a new alias with no marker is an ordinary UNMARKED site, and
# "ratify first, then mark" is the message that edit needs. This check
# exists for the edits the marker check lets through — a declaration
# going quiet where it stands, and a name minted at a marked site.
#
# IT READS THE SCAN'S OWN RECORDS, handed in as $1, and does not go over
# the tree a second time. `names` is a mode of the same reader over the
# same record set, so the census cannot see a declaration the scan did
# not — which is the property `gate_bound_reader`'s one-function note
# asks for, and the drift it warns about arrives the moment the census
# grows a second pass with a filter of its own.
gate_alias_roster_census() {
  local seen entry path line extra="" missing="" gone="" msg=""
  local -A declared=() rostered=()
  seen=$(printf '%s\n' "$1" | gate_bound_reader names)
  while IFS= read -r line; do
    if [ -n "$line" ]; then declared["$line"]=1; fi
  done <<< "$seen"
  for entry in ${BOUNDS_ALIAS_ROSTER[@]+"${BOUNDS_ALIAS_ROSTER[@]}"}; do
    path=${entry%% *}
    if [ -f "$path" ]; then rostered["$entry"]=1; else gone+="  $entry"$'\n'; fi
  done
  for line in "${!declared[@]}"; do
    if [ -z "${rostered["$line"]+set}" ]; then extra+="  $line"$'\n'; fi
  done
  for line in "${!rostered[@]}"; do
    if [ -z "${declared["$line"]+set}" ]; then missing+="  $line"$'\n'; fi
  done
  if [ -n "$gone" ]; then
    printf 'ROSTERED, FILE NOT IN THE TREE:\n'
    printf '%s' "$gone" | sort
    msg="$(gate_name): the roster entry listed above under ROSTERED, FILE NOT IN THE TREE names a path this tree does not have. A roster entry is a register of a LIVE blind spot — a name whose uses this matcher cannot read — so an entry whose declaration is gone registers nothing and this gate cannot tell dead decoration from an alias that was retired without its entry. If the alias was RETIRED, delete the entry in that same change. If it MOVED, re-anchor the entry to the new path (the declaration at the new path is a site and carries its marker there). Do not leave the entry standing"
  fi
  if [ -n "$missing" ]; then
    printf 'ROSTERED, NO DECLARATION FOUND:\n'
    printf '%s' "$missing" | sort
    msg="${msg:+$msg
}$(gate_name): this gate can no longer see the roster entry listed above under ROSTERED, NO DECLARATION FOUND — the file is still there and its declaration is not in a spelling this matcher catches. Minted through a macro, so there is no \`trait <name>\` token to read (KNOWN GAP 4), assembled across two statements (KNOWN GAP 1), or renamed. KNOWN GAP 3's ONLY defence is that the declaration fires and carries its marker, so that defence is now gone while every use of the name goes on spreading. Spell the declaration back, or re-derive the roster and say in the entry what stands in its place; do NOT delete the entry to make this green"
  fi
  if [ -n "$extra" ]; then
    printf 'DECLARATION FOUND, NOT ROSTERED:\n'
    printf '%s' "$extra" | sort
    msg="${msg:+$msg
}$(gate_name): the trait declaration listed above under DECLARATION FOUND, NOT ROSTERED is not on this gate's alias roster. It hands a Bounds/Enclosure door to a NAME, and every USE of that name is a bound this matcher cannot read (KNOWN GAP 3) — including uses no marker covers. The declaration's marker does not cover it: a marker answers for its own statement, and the name's uses are not that statement. Add a roster entry naming the ratification that licenses the name, or spell the bound out at the use sites where the matcher can see it"
  fi
  if [ -n "$msg" ]; then
    gate_error "$msg"
    exit 1
  fi
}

gate() {
  gate_require_crate_sources
  gate_exact_skip_subject
  local records lines sites marked verdicts status=0
  # The shared CODE-ONLY view in its STATEMENT record shape, so comment
  # text and literal bodies never reach the matcher and a declaration
  # arrives with its whole `where` clause whatever the line breaks (see
  # the header). Read ONCE: the marker check and the census are two
  # questions about one record set.
  records=$(gate_rust_code --statements "${GATE_SOURCE_FILES[@]}" | gate_matcher)
  # The line view of the same files, which the marker walk reads to place
  # a record's first word on its line.
  if ! lines=$(gate_rust_code "${GATE_SOURCE_FILES[@]}"); then
    gate_error "$(gate_name): the shared Rust reader could not build the line view, so where each site stands is unknown — that is not a pass"
    exit 1
  fi
  sites=$(bounds_sites "$records") || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the site walk over the scan's records" "$status" \
    "What it did not read is unknown."
  marked=$(python3 "$BOUNDS_MARKERS" bounds \
    <(printf '%s\n' "$sites") \
    <(printf '%s\n' "$lines") \
    <(printf '%s\n' "${GATE_SOURCE_FILES[@]}")) || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker walk (site_markers.py)" "$status" "What it did not read is unknown."
  local classes
  classes=$(printf '%s\n' "${BOUNDS_CLASSES[@]}" | awk '{ print $1 }')
  verdicts=$(printf '%s\n' "$marked" | awk -F'\t' -v CLASSES="$classes" '
    BEGIN { n = split(CLASSES, c, "\n"); for (i = 1; i <= n; i++) known[c[i]] = 1 }
    /^STALE / { print "STALE " substr($0, 7) " (a marker no site'"'"'s walk reaches)"; next }
    /^MALFORMED / { print "CLASS " substr($0, 11) " (does not parse as // bounds: CLASS — REASON)"; next }
    NF >= 5 {
      site = $3; cls = $4; why = $5
      sites_n++; occ += $2
      if (cls == "-") { print "UNMARKED " site; next }
      if (cls == "<malformed>") next
      if (!(cls in known)) { print "CLASS " site ": class " cls " is not a ruling this gate knows"; next }
      if (why ~ /^[ \t]*$/) { print "CLASS " site ": " cls " with no reason"; next }
      by[cls]++
    }
    END {
      s = ""
      for (k in by) s = s (s == "" ? "" : ", ") k " " by[k]
      printf "COUNT %d %d %s\n", sites_n + 0, occ + 0, s
    }') || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker check" "$status" "What it did not compare is unknown."
  local rule line hit any=false
  for rule in "${BOUNDS_RULES[@]}"; do
    hit=false
    while IFS= read -r line; do
      case "$line" in
        "$rule "*) printf 'BOUNDS %s: %s\n' "$rule" "${line#"$rule "}"; hit=true ;;
      esac
    done <<< "$verdicts"
    if [ "$hit" = true ]; then
      any=true
      gate_error "$(gate_name) $rule: $(bounds_rule_message "$rule")"
    fi
  done
  [ "$any" = false ] || exit 1
  gate_alias_roster_census "$records"
  local n_sites n_occ by_class
  read -r n_sites n_occ by_class < <(printf '%s\n' "$verdicts" | sed -n 's/^COUNT //p')
  gate_ok "every compound Bounds/Enclosure bound carries its ruling's marker: $n_sites sites ($n_occ occurrences -- bracket doors standing in a compound group, plus one for each record caught only as a trait declaration; by class: $by_class), with no stale marker; and the ${#BOUNDS_ALIAS_ROSTER[@]} rostered alias names are each declared where their entry says, with no unrostered declaration beside them"
}

# THE CLEAN FIXTURE CARRIES THE ROSTER'S OWN SUBJECT, and it has to. The
# census reports a roster entry whose file is not in the tree, so a clean
# tree is one where every rostered declaration is present, spelled the
# way the matcher reads it, and MARKED, as every site is: without it
# every fixture would red on the roster rather than on what it plants.
# The declarations are synthesised from the roster's entries, never
# spelled a second time.
gate_plant_clean() {
  local entry path name
  gate_plant_clean_sources "$1"
  # The anchored skip's home is one more of this gate's own subjects,
  # for the reason `lib.sh` gives at `gate_exact_skip`.
  gate_exact_skip_plant_home "$1"
  for entry in ${BOUNDS_ALIAS_ROSTER[@]+"${BOUNDS_ALIAS_ROSTER[@]}"}; do
    path=${entry%% *}; name=${entry##* }
    mkdir -p "$1/${path%/*}"
    {
      printf '// bounds: driver — planted: the rostered alias %s\n' "$name"
      printf 'pub trait %s: Decide + Bounds {}\n' "$name"
    } > "$1/$path"
  done
}

# The two operand orders are SEPARATE cases, planted one at a time: a
# single fixture carrying both would still fire if only one spelling
# matched, which is exactly the blindness being guarded against.
plant_decide_first() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f<T: Decide + Bounds>(_t: T) {}\n' > "$1/crates/planted/src/lib.rs"
}

plant_bounds_first() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f<T: Bounds + Decide>(_t: T) {}\n' > "$1/crates/planted/src/lib.rs"
}

# KNOWN GAP 2's positive half: the equivalent spelling of dual.rs's
# `where Self: SpanLocate` + sole `T: Bounds` impl. The gate MUST fire on it,
# which is what makes the header's "the supertrait spelling evades the
# grep" a measured fact rather than an assertion — this case goes red the
# day someone widens the matcher enough to stop catching the written form.
plant_dual_equivalent_spelling() {
  mkdir -p "$1/crates/planted/src"
  printf 'impl<T: Bounds + KinkJacobian> Bounds for Dual<T> {}\n' > "$1/crates/planted/src/lib.rs"
}

# The ALIAS cases, and the reason they are planted one spelling at a time
# for the same reason the two operand orders are: the gate was blind to
# BOTH `Decide + CertifiedBounds` orders while its own header asserted it
# fired on them, and a fixture carrying both would still pass with only
# one spelling matched.
plant_certified_decide_first() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f<T: Decide + CertifiedBounds>(_t: T) {}\n' > "$1/crates/planted/src/lib.rs"
}

plant_certified_bounds_first() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f<T: geom_core::CertifiedBounds + Decide>(_t: T) {}\n' > "$1/crates/planted/src/lib.rs"
}

# The path prefix on the SECOND door is its own case, and it is the one
# element of the reader nothing else exercises: `geom/src/curves/nurbs.rs`
# already writes `impl<T: geom_core::CertifiedBounds>`, so the qualified
# spelling beside a `Decide` is realistic, and a reader that took
# `geom_core` for the trait and `CertifiedBounds` for nothing leaves
# every other case green.
plant_certified_path_prefixed() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f<T: Decide + geom_core::CertifiedBounds>(_t: T) {}\n' > "$1/crates/planted/src/lib.rs"
}

# The three alias DECLARATIONS the declaration test catches on one line: a
# `+` PAIR; a SOLE supertrait (`trait Bracket: CertifiedBounds`), which
# carries both bracket doors with no `+` anywhere and no second term, so
# no grouping reaches it; and the `where Self:` spelling. The multi-line
# form of the third is `plant_rustfmt_where_block` and it fires too, so
# these are no longer the boundary of what is read -- what GAP 4 keeps is
# a declaration with no `trait <name>` token at all. The first draft of
# this gate claimed a mitigation on the strength of the pair spelling
# alone, which was S59's own defect one turn later, minted by the fix that
# closes it.
plant_non_bounds_alias_declaration() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub trait Bracket: Bounds + CertifiedEnclosure {}\n' > "$1/crates/planted/src/lib.rs"
}

plant_sole_supertrait_alias() {
  mkdir -p "$1/crates/planted/src"
  {
    printf 'pub trait Bracket: CertifiedBounds {}\n'
    printf 'pub fn k<T: Decide + Bracket>(_t: T) {}\n'
  } > "$1/crates/planted/src/lib.rs"
}

plant_where_self_alias() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub trait Bracket where Self: CertifiedBounds {}\n' > "$1/crates/planted/src/lib.rs"
}

# THE SPELLINGS `+` IS NOT, one fixture each and must-FIRE. Each writes
# the same obligation as `T: Decide + Bounds` with no `+` between the two
# doors: the constraints repeated on one parameter, the same split
# between the generic list and the `where` clause, and the pair broken
# across lines. Planted one at a time because a bundle in the must-FIRE
# direction passes when ONE spelling matches, which is the blindness
# being guarded against.
plant_where_clause_pair() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f<T>(_t: T) where T: Decide, T: Bounds {}\n' > "$1/crates/planted/src/lib.rs"
}

plant_generic_list_and_where() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn g<T: Decide>(_t: T) where T: Bounds {}\n' > "$1/crates/planted/src/lib.rs"
}

plant_bound_split_across_lines() {
  mkdir -p "$1/crates/planted/src"
  {
    printf 'pub fn h<T>(_t: T)\n'
    printf 'where\n'
    printf '    T: Bounds\n'
    printf '        + Decide,\n'
    printf '{\n'
    printf '}\n'
  } > "$1/crates/planted/src/lib.rs"
}

# THE FORM `rustfmt --edition 2021` CONVERGES ON from the single-line
# `where Self:` declaration above, and the reason a record is a STATEMENT
# rather than a line: this is the resting state of the caught spelling,
# so a matcher blind to it is blind to what the formatter leaves behind.
# THE SUPERTRAIT IS `Decide` AND THAT IS THE POINT: with a bracket-named
# supertrait on the first line the declaration is caught by that line
# alone, so the case would pass on a reader that never sees the `where`
# block and prove nothing about it.
plant_rustfmt_where_block() {
  mkdir -p "$1/crates/planted/src"
  {
    printf 'pub trait Bracket: Decide\n'
    printf 'where\n'
    printf '    Self: Bounds,\n'
    printf '{\n'
    printf '}\n'
  } > "$1/crates/planted/src/lib.rs"
}

# A WRAPPER TYPE'S OWN COMPOUND BOUND, must-FIRE, and the twin of the
# near miss below: `Sym<T>` is the target here and it both decides and
# reads brackets, so the grouping that refuses the near miss must not
# refuse this.
plant_wrapper_type_compound() {
  mkdir -p "$1/crates/planted/src"
  {
    printf 'impl<T> AtRestPolicy for geom_core::Sym<T>\n'
    printf 'where\n'
    printf '    geom_core::Sym<T>: Decide + geom_core::Bounds,\n'
    printf '{\n'
    printf '}\n'
  } > "$1/crates/planted/src/lib.rs"
}

# A SCALAR THAT DECIDES WITH ITS VALUE CHANNEL BRACKETED BESIDE IT,
# must-FIRE: the two targets are two names for one scalar's halves.
plant_value_channel_bracket() {
  mkdir -p "$1/crates/planted/src"
  {
    printf 'fn f<T: Decide>(_t: T)\n'
    printf 'where\n'
    printf '    T::Value: Bounds,\n'
    printf '{\n'
    printf '}\n'
  } > "$1/crates/planted/src/lib.rs"
}

# Its near miss, must-PASS: a value channel bracketed where nothing else
# is asked of the scalar it belongs to.
plant_value_channel_bracket_alone() {
  mkdir -p "$1/crates/planted/src"
  printf 'fn f<T, U: Decide>(_t: T, _u: U) where T::Value: Bounds {}\n' > "$1/crates/planted/src/lib.rs"
}

# The property that stops this being S56/S59 a third time: the matcher is
# shaped by the NAME, so an alias that does not exist yet is already
# covered. This case goes red the day someone narrows `\w*Bounds` back to
# an enumeration of the names in the tree today.
plant_unknown_alias() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f<T: Decide + RingBounds>(_t: T) {}\n' > "$1/crates/planted/src/lib.rs"
}

# The `…Enclosure` rows (DUAL-DESIGN DL4): a compound naming the
# certified door, `CertifiedEnclosure`, with no marker must fire,
# in both operand orders — planted one at a time for the same blindness
# reason as the `Bounds` pair — and the name-shaped matcher covers an
# `…Enclosure` alias that does not exist in the tree today, exactly as
# it covers `RingBounds`. The suffix is what reads the
# `CertifiedEnclosure` compounds the tree's markers cover.
plant_enclosure_decide_first() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f<T: Decide + CertifiedEnclosure>(_t: T) {}\n' > "$1/crates/planted/src/lib.rs"
}

plant_enclosure_bounds_side_first() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f<T: geom_core::CertifiedEnclosure + Decide>(_t: T) {}\n' > "$1/crates/planted/src/lib.rs"
}

plant_unknown_enclosure_alias() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f<T: Decide + RingEnclosure>(_t: T) {}\n' > "$1/crates/planted/src/lib.rs"
}

# `Certifies` names no bracket door, so it does not fire sole, beside a
# decision bound, in a `where` clause, or on a lane type's declaration.
plant_certifies_without_a_bracket_door() {
  mkdir -p "$1/crates/planted/src"
  {
    printf 'pub fn f<T: geom_core::Certifies>(_t: T) {}\n'
    printf 'pub fn g<T: Certifies + AtRestPolicy>(_t: T) {}\n'
    printf 'pub fn h<T>(_t: T) where T: Decide, T: Certifies {}\n'
    printf 'pub struct Lane<T: geom_core::Certifies> { run: fn(T) }\n'
    printf 'pub trait Policy: Certifies + AtRestPolicy {}\n'
  } > "$1/crates/planted/src/lib.rs"
}

# Beside a bracket door it is a second bound term, and a deciding one.
plant_certifies_beside_bounds() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f<T: Certifies + Bounds>(_t: T) {}\n' > "$1/crates/planted/src/lib.rs"
}

plant_certifies_beside_certified_bounds() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f<T>(_t: T) where T: geom_core::CertifiedBounds, T: geom_core::Certifies {}\n' > "$1/crates/planted/src/lib.rs"
}

# The NEAR MISS, and the case that keeps the widening honest. A SOLE
# bracket bound is outside this gate's class by construction; a matcher
# that fired on it would red geom-brep/src/ssi/enclose.rs, geom/src/net.rs
# and both geom nurbs files, and the cheap way green would be to mark
# them -- which is how a gate stops guarding the case it was written for.
# The four TRAIT forms are the same bound on a trait's own type
# parameter, and they are here because the declaration test read that
# parameter's colon as the supertrait colon and fired. Each names one
# thing the skip has to get right: a bare list, a `<…>` nested inside it
# (the depth a regex approximation gets wrong), and an `Fn(..) -> ..`
# parameter in BOTH orders — the arrow's `>` closes the list early for a
# counter that does not know it, and only the order with the certified
# parameter AFTER the arrow shows it.
# Bundled rather than planted one at a time, and the asymmetry is not an
# oversight: in the must-FIRE direction a bundle passes when one spelling
# matches, so it hides blindness; in the must-NOT-fire direction any one
# line firing fails the case, so a bundle is strictly stronger.
plant_sole_bracket_bounds() {
  mkdir -p "$1/crates/planted/src"
  {
    printf 'pub fn a<T: CertifiedBounds>(_t: T) {}\n'
    printf 'pub fn b<T: geom_core::CertifiedBounds>(_t: T) {}\n'
    printf 'pub fn c<T: Bounds>(_t: T) {}\n'
    printf 'pub struct S<T: CertifiedBounds, P: ControlPoint<T>>(T, P);\n'
    printf 'pub trait ArrivalSpec<T: CertifiedBounds> {}\n'
    printf 'pub trait Carrier<T: CertifiedBounds, P: ControlPoint<T>> {}\n'
    printf 'pub trait Arrow<F: Fn(u8) -> u8, T: CertifiedBounds> {}\n'
    printf 'pub trait Arrow2<T: CertifiedBounds, F: Fn(u8) -> u8> {}\n'
  } > "$1/crates/planted/src/lib.rs"
}

# THE NEAR MISSES THE GROUPING ITSELF OWES, must-NOT-fire and bundled
# for the reason above: any one line firing fails the case. A SOLE
# bracket bound is outside the class wherever it is written, and the
# `where` clause is where the widening could most easily forget that;
# two DIFFERENT parameters bounded one each are two bounds and not one
# compound; and a wrapper type bounded beside its own parameter is the
# shape the tree writes today (`topo`'s `AtRestPolicy` impl for
# `Sym<T>`) — `Sym<T>` decides, `T` is
# handed brackets, and reading the trailing identifier of the first
# target instead of the whole expression collapses them into one
# parameter that does both.
plant_where_clause_near_misses() {
  mkdir -p "$1/crates/planted/src"
  {
    printf 'pub fn a<T>(_t: T) where T: CertifiedBounds {}\n'
    printf 'pub fn b<T, U>(_t: T, _u: U) where T: Decide, U: Bounds {}\n'
    printf 'impl<T> AtRestPolicy for geom_core::Sym<T>\n'
    printf 'where\n'
    printf '    geom_core::Sym<T>: Decide,\n'
    printf '    T: geom_core::CertifiedBounds,\n'
    printf '{\n'
    printf '}\n'
  } > "$1/crates/planted/src/lib.rs"
}

# THE TWO NON-TERMS, ONE FIXTURE EACH AND NOT BUNDLED, which is the one
# place this file departs from "bundle the must-NOT-fire cases". A
# bundle is stronger against a matcher that fires; it is weaker as a
# MUTATION target, and these two guard two independent skips in the
# reader (the tick, and the `?`). Separated, backing either skip out
# reds exactly one case and names which rule was lost.
#
# WHY THEY ARE NOT TERMS is at the reader: neither grants a capability,
# so neither is the extra bound the scope rule refuses. Before this
# rule the two were read oppositely -- `?Sized` counted as a term and a
# lifetime did not -- so `T: ?Sized + Bounds` fired and `T: 'a + Bounds`
# did not, on the same reading of the same rule.
plant_lifetime_bound_sole() {
  mkdir -p "$1/crates/planted/src"
  # Double-quoted, so the lifetime tick is a literal character.
  printf "pub fn a<'a, T: 'a + Bounds>(_t: &'a T) {}\n" > "$1/crates/planted/src/lib.rs"
}

plant_relaxed_bound_sole() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn a<T: ?Sized + Bounds>(_t: &T) {}\n' > "$1/crates/planted/src/lib.rs"
}

# And the other direction, one spelling per fixture as every must-FIRE
# case here is: a non-term does not make a compound bound, and it does
# not stop one either.
plant_lifetime_beside_compound() {
  mkdir -p "$1/crates/planted/src"
  # Double-quoted for the tick, as the sole-bound case above is.
  printf "pub fn a<'a, T: 'a + Decide + Bounds>(_t: &'a T) {}\n" > "$1/crates/planted/src/lib.rs"
}

plant_relaxed_beside_compound() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn a<T: ?Sized + Decide + Bounds>(_t: &T) {}\n' \
    > "$1/crates/planted/src/lib.rs"
}

# THE THREE FORMS THE CODE-ONLY VIEW BUYS, and they are must-NOT-fire
# cases because each one FIRED before the conversion: a trailing comment
# naming the spelling, a one-line block comment around it, and the
# spelling inside a string literal. On the tree as it stands the swap
# moves no hit, so these fixtures are the only place the change is
# observable — without them the reader could be reverted to the
# leading-`//` strip and every case here would stay green.
#
# BUNDLED, and the asymmetry is the same one `plant_sole_bracket_bounds`
# states: in the must-NOT-fire direction any one line firing fails the
# case, so a bundle is strictly stronger than three separate fixtures.
plant_spelling_in_comments_and_literals() {
  mkdir -p "$1/crates/planted/src"
  {
    printf 'pub fn a<T: Bounds>(_t: T) {} // never write Decide + Bounds here\n'
    printf '/* a Decide + Bounds pairing belongs in the ratified ledger */\n'
    printf 'pub const WHY: &str = "Decide + Bounds is ratified per file";\n'
  } > "$1/crates/planted/src/lib.rs"
}

# The definition skip is NARROW, and these two fixtures are what hold it
# narrow. The first is real.rs carrying BOTH skipped definition lines AND
# an ordinary compound signature below them: the gate must still fire, so
# the skip costs two lines rather than the file. The second is the edit
# the skip must NOT survive -- the alias GIVEN `Decide`, which would make
# every sole `T: CertifiedBounds` in the tree a decide-and-bracket
# parameter without a single call site changing. A skip keyed on the name
# passes it silently; the exact-text skip fires.
plant_real_rs_signature() {
  mkdir -p "$1/crates/geom-core/src"
  {
    printf 'pub trait CertifiedBounds: Bounds + CertifiedEnclosure {}\n'
    printf 'impl<T: Bounds + CertifiedEnclosure> CertifiedBounds for T {}\n'
    printf 'pub fn planted<T: Decide + Bounds>(_t: T) {}\n'
  } > "$1/crates/geom-core/src/real.rs"
}

plant_real_rs_alias_redefined() {
  mkdir -p "$1/crates/geom-core/src"
  printf 'pub trait CertifiedBounds: Decide + Bounds + CertifiedEnclosure {}\n' \
    > "$1/crates/geom-core/src/real.rs"
}

# THE ALIAS-ROSTER CASES. Each plants ONE edit that the MARKER CHECK lets
# through -- the declaration it plants carries its marker, where it has
# one at all -- because an edit the marker check already reds says
# nothing about this check.
#
# The declaration going quiet WHERE IT STANDS: the spelling below is one
# this reader cannot read as a declaration -- the trait's NAME is pasted
# by a macro, so there is no `trait <name>` token for the declaration
# test to find (KNOWN GAP 4). The macro body is still a compound bound on
# `$n`, and it carries its marker, so the marker check is silent. Line
# breaks are no longer such a spelling: a record is a statement, so the
# multi-line `where` block rustfmt converges on arrives whole. Without
# this check the edit removes KNOWN GAP 3's whole defence with nothing
# red anywhere.
plant_alias_declaration_gone_silent() {
  mkdir -p "$1/crates/profile/src/path"
  {
    printf 'macro_rules! carrier {\n'
    printf '    ($n:ident) => {\n'
    printf '        // bounds: lb3 — planted: the alias, pasted by a macro\n'
    printf '        pub trait $n: Decide + Bounds {}\n'
    printf '    };\n'
    printf '}\n'
    printf 'carrier!(ArcCarrierScalar);\n'
  } > "$1/crates/profile/src/path/arc_fillet.rs"
}

# THE SAME DECLARATION IN THE FORM `rustfmt --edition 2021` CONVERGES ON,
# and it is a must-NOT-fire case: the census SEES it, so KNOWN GAP 3's
# defence is intact and nothing is owed. It reds the day a record stops
# being a statement. Its marker stands above the record's first line, the
# one the walk starts from.
plant_alias_declaration_rustfmt_block() {
  mkdir -p "$1/crates/profile/src/path"
  {
    printf '// bounds: lb3 — planted: the rostered alias in the rustfmt where block\n'
    printf 'pub trait ArcCarrierScalar: Decide\n'
    printf 'where\n'
    printf '    Self: Bounds,\n'
    printf '{\n'
    printf '}\n'
  } > "$1/crates/profile/src/path/arc_fillet.rs"
}

# The RENAME, which is the same file with a different name in it: the
# roster entry goes missing AND an unrostered declaration appears, so this
# is the case that shows the two halves compose into one diagnosis. It is
# asserted on the `extra` half, which the fixture above cannot produce.
plant_alias_renamed() {
  mkdir -p "$1/crates/profile/src/path"
  {
    printf '// bounds: lb3 — planted: the alias, renamed\n'
    printf 'pub trait ArcCarrier: Decide + Bounds {}\n'
  } > "$1/crates/profile/src/path/arc_fillet.rs"
}

# A SECOND alias minted and MARKED: the marker check is silent on it (the
# site carries a known class and a reason), and the new name's uses would
# then spread with nothing recording that they exist. A marker answers
# for its statement; what it cannot answer for is every later use of the
# name the statement mints, and this is the check that asks for that.
plant_new_alias_marked() {
  mkdir -p "$1/crates/planted/src"
  {
    printf '// bounds: quadrature — planted: a new alias, marked\n'
    printf 'pub trait TubeCarrier: Decide + Bounds {}\n'
  } > "$1/crates/planted/src/lib.rs"
}

# THE PRICE OF THE ROSTER, planted rather than left to be discovered: an
# alias carrying only BRACKET doors is outside this gate's class, and it
# is still asked for an entry, because what the roster registers is a name
# whose uses this matcher cannot read — not a verdict that the name is
# illegal. The entry is where somebody says which of the two it is. Its
# declaration is a site, so it carries a marker too.
plant_bracket_only_alias_marked() {
  mkdir -p "$1/crates/planted/src"
  {
    printf '// bounds: quadrature — planted: a bracket-only alias, marked\n'
    printf 'pub trait TubeBracket: CertifiedBounds {}\n'
  } > "$1/crates/planted/src/lib.rs"
}

# THE ALIAS MOVED, and the MARKER CHECK is what reports it when the move
# leaves its marker behind: the declaration at the new path is an
# ordinary site, and the marker check runs before the census, so this
# case never reaches the roster check at all.
plant_alias_declaration_moved() {
  mkdir -p "$1/crates/profile/src/path"
  rm -f "$1/crates/profile/src/path/arc_fillet.rs"
  printf 'pub trait ArcCarrierScalar: Decide + Bounds {}\n' \
    > "$1/crates/profile/src/path/arc_fillet2.rs"
}

# THE ALIAS RETIRED — the case the header used to assert was safe because
# "its entry leaves in the change that retires it", with nothing checking
# that it did. The declaration's file is gone and the entry stands; the
# marker check has nothing to say (there is no declaration anywhere, and
# its marker went with its file) and the census is the only reader left.
plant_roster_file_gone() {
  rm -f "$1/crates/profile/src/path/arc_fillet.rs"
}

# KNOWN GAP 3 ITSELF, MEASURED. The declaration in its rostered home, and
# the three shapes `family.rs` actually writes the name in — a free
# function, a public trait generic over it, and an impl block — unmarked.
# The gate must PASS: `T: ArcCarrierScalar` is character for character
# the sole bracket bound `plant_sole_bracket_bounds` pins as
# must-NOT-fire, which is why no WIDENING of the matcher separates them
# and why the answer to D68 is not a bigger regex. A matcher keyed on the
# ROSTER's names does separate them — read the header's GAP 3 for what it
# costs. This case goes RED the day such a matcher is built, and GAP 3
# has to be rewritten in the same change.
plant_alias_uses_invisible() {
  mkdir -p "$1/crates/planted/src"
  {
    printf 'pub fn open_arc<T: ArcCarrierScalar>(_t: T) {}\n'
    printf 'pub trait ArrivalSpec<T: ArcCarrierScalar> {}\n'
    printf 'impl<T: ArcCarrierScalar> ArrivalSpec<T> for Center<T> {}\n'
  } > "$1/crates/planted/src/lib.rs"
}

# THE DECLARATION TEST'S OWN NEAR MISS, and it is D102's named construct:
# a trait generic over a SOLE bracket bound, unmarked. The marker check
# and the census read the one reader's two halves, so delete its balanced
# `<…>` skip and this case reds -- asking for a marker and a roster entry
# for a name that aliases nothing.
plant_trait_generic_sole_bracket() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub trait ArrivalSpec<T: CertifiedBounds> {}\n' > "$1/crates/planted/src/lib.rs"
}

# A COMPOUND BOUND IN A FILE WHOSE PATH CARRIES A COLON, beside a MARKED
# file whose path is a PREFIX of it. `boxes.rs:x.rs` is a different file
# from `boxes.rs` — a `:` is legal in a path here and in git — and its
# bound is unmarked, so it is a site with no marker: the marker walk reads
# the file the record names, and the prefix file's marker covers nothing
# in it.
#
# THE CASE IS ASSERTED ON THE PATH, which is the other half of the same
# column reading: the diagnosis NAMES the colon-carrying file whole,
# rather than naming the marked file it merely begins with.
plant_colon_path_beside_entry() {
  mkdir -p "$1/crates/topo/src"
  {
    printf '// bounds: driver — planted: the marked file the next path begins with\n'
    printf 'pub fn f<T: Decide + Bounds>(_t: T) {}\n'
  } > "$1/crates/topo/src/boxes.rs"
  printf 'pub fn f<T: Decide + Bounds>(_t: T) {}\n' \
    > "$1/crates/topo/src/boxes.rs:x.rs"
}

# THE READER'S OWN HALF OF THE SAME SPLIT, planted in both directions on
# one path. `a:Bounds.rs` carries a colon AND ends in a bracket door's
# name, so a text half taken as "the record less everything up to its
# first colon" hands the walk `Bounds.rs:1: pub fn c<T: Bounds>…` — the
# PATH read as code, a target keyed with `Bounds` and `rs` beside it, and
# a SOLE bracket bound reported as a compound one. That is the cry-wolf
# direction, and the must-NOT-fire case below is the whole guard for it;
# the must-FIRE case beside it says the same split has not gone blind in
# the other direction, and that the file is named whole when it does
# fire.
plant_colon_path_sole_bound() {
  mkdir -p "$1/crates/topo/src/boolean"
  printf 'pub fn c<T: Bounds>(_t: T) {}\n' \
    > "$1/crates/topo/src/boolean/a:Bounds.rs"
}

plant_colon_path_compound_bound() {
  mkdir -p "$1/crates/topo/src/boolean"
  printf 'pub fn c<T: Decide + Bounds>(_t: T) {}\n' \
    > "$1/crates/topo/src/boolean/a:Bounds.rs"
}

# --- THE MARKER CASES -------------------------------------------------
#
# Each red the marker check owns, one fixture each, and the forms a
# marker may take, bundled in the must-NOT-fire direction for the reason
# `plant_sole_bracket_bounds` gives.

# THE RIDE-ALONG THE OLD PER-FILE PIN EXISTED FOR, now a red of its own: a
# second compound bound in a file that already carries a marked one. The
# marker covers its own statement and stops at the `}` that ends it, so
# the second statement is a site with no marker.
plant_unmarked_beside_marked() {
  mkdir -p "$1/crates/planted/src"
  {
    printf '// bounds: driver — planted: the marked seam\n'
    printf 'pub fn seam<T: Decide + Bounds>(_t: T) {}\n'
    printf 'pub fn second_seam<T: Decide + Bounds>(_t: T) {}\n'
  } > "$1/crates/planted/src/lib.rs"
}

# A BLANK LINE ENDS THE WALK, so a marker above one marks nothing: the
# site below is unmarked and the marker is stale, and the case asserts
# both halves of that one diagnosis.
plant_marker_beyond_a_blank_line() {
  mkdir -p "$1/crates/planted/src"
  {
    printf '// bounds: driver — planted: a marker parted from its site\n'
    printf '\n'
    printf 'pub fn seam<T: Decide + Bounds>(_t: T) {}\n'
  } > "$1/crates/planted/src/lib.rs"
}

# A MARKER NO SITE REACHES: its bound went sole (or went), and the marker
# stayed. It goes in the change that took its site.
plant_marker_stale() {
  mkdir -p "$1/crates/planted/src"
  {
    printf '// bounds: driver — planted: the bound below went sole\n'
    printf 'pub fn seam<T: Bounds>(_t: T) {}\n'
  } > "$1/crates/planted/src/lib.rs"
}

# A CLASS THE GATE DOES NOT KNOW: no ruling of BOUNDS_CLASSES is named.
plant_marker_unknown_class() {
  mkdir -p "$1/crates/planted/src"
  {
    printf '// bounds: convenient — planted: no ruling of this name\n'
    printf 'pub fn seam<T: Decide + Bounds>(_t: T) {}\n'
  } > "$1/crates/planted/src/lib.rs"
}

# A KNOWN CLASS WITH NO REASON, in both spellings: the dash with nothing
# after it, and the class alone.
plant_marker_empty_reason() {
  mkdir -p "$1/crates/planted/src"
  {
    printf '// bounds: driver —\n'
    printf 'pub fn seam<T: Decide + Bounds>(_t: T) {}\n'
  } > "$1/crates/planted/src/lib.rs"
}

plant_marker_class_alone() {
  mkdir -p "$1/crates/planted/src"
  {
    printf '// bounds: driver\n'
    printf 'pub fn seam<T: Decide + Bounds>(_t: T) {}\n'
  } > "$1/crates/planted/src/lib.rs"
}

# A MARKER THAT DOES NOT PARSE: no class at all.
plant_marker_malformed() {
  mkdir -p "$1/crates/planted/src"
  {
    printf '// bounds:\n'
    printf 'pub fn seam<T: Decide + Bounds>(_t: T) {}\n'
  } > "$1/crates/planted/src/lib.rs"
}

# THE FORMS A MARKER TAKES, must-NOT-fire and bundled: above the site,
# above its doc comment's end and its attribute, wrapped over two comment
# lines, trailing the site's own line, on a multi-line `where` signature,
# and on a test module's site, which is a site like any other.
plant_marker_forms() {
  mkdir -p "$1/crates/planted/src"
  {
    printf '// bounds: driver — planted: above the site\n'
    printf 'pub fn a<T: Decide + Bounds>(_t: T) {}\n'
    printf '/// A doc line.\n'
    printf '// bounds: blend — planted: between the doc comment and the attribute,\n'
    printf '// wrapped onto a second line\n'
    printf '#[must_use]\n'
    printf 'pub fn b<T: Decide + Bounds>(_t: T) -> u8 { 0 }\n'
    printf 'pub fn c<T: Decide + Bounds>(_t: T) {} // bounds: seat-4 — planted: trailing\n'
    printf '// bounds: at-rest — planted: a multi-line where signature\n'
    printf 'pub fn d<T>(_t: T)\n'
    printf 'where\n'
    printf '    T: Bounds\n'
    printf '        + Decide,\n'
    printf '{\n'
    printf '}\n'
    printf '#[cfg(test)]\n'
    printf 'mod tests {\n'
    printf '    // bounds: quadrature — planted: a test row is a site\n'
    printf '    fn row<T: Decide + Bounds>(_t: T) {}\n'
    printf '}\n'
  } > "$1/crates/planted/src/lib.rs"
}

# A MARKER COVERS ITS STATEMENT, planted rather than left to be assumed:
# a second compound bound written into a signature that already carries
# a marked one PASSES here. That is KNOWN GAP 6's residue measured, and
# this case reds the day the marker check reads per bound rather than
# per statement, which is the day that gap is rewritten.
plant_second_bound_on_one_record() {
  mkdir -p "$1/crates/planted/src"
  {
    printf '// bounds: driver — planted: one marker, one statement, two bounds\n'
    printf 'pub fn seam<T: Decide + Bounds, U: Decide + CertifiedBounds>(_t: T, _u: U) {}\n'
  } > "$1/crates/planted/src/lib.rs"
}

gate_selftest() {
  local want="compound Bounds/Enclosure bound with no"
  gate_selftest_clean
  # A `grep` that cannot run is the failure this gate cannot see for
  # itself: it produces no hits, and no hits is what a clean tree
  # produces. Proved here rather than asserted, because before
  # `gate_grep` this exact fixture printed OK and exited 0.
  gate_selftest_without_tool grep "it is grep saying it could not search"
  gate_selftest_case "$want" plant_decide_first
  gate_selftest_case "$want" plant_bounds_first
  gate_selftest_case "$want" plant_certified_decide_first
  gate_selftest_case "$want" plant_certified_bounds_first
  gate_selftest_case "$want" plant_certified_path_prefixed
  gate_selftest_case "$want" plant_certifies_beside_bounds
  gate_selftest_case "$want" plant_certifies_beside_certified_bounds
  gate_selftest_case "$want" plant_unknown_alias
  gate_selftest_case "$want" plant_enclosure_decide_first
  gate_selftest_case "$want" plant_enclosure_bounds_side_first
  gate_selftest_case "$want" plant_unknown_enclosure_alias
  gate_selftest_case "$want" plant_non_bounds_alias_declaration
  gate_selftest_case "$want" plant_sole_supertrait_alias
  gate_selftest_case "$want" plant_where_self_alias
  gate_selftest_case "$want" plant_where_clause_pair
  gate_selftest_case "$want" plant_generic_list_and_where
  gate_selftest_case "$want" plant_bound_split_across_lines
  gate_selftest_case "$want" plant_rustfmt_where_block
  gate_selftest_case "$want" plant_wrapper_type_compound
  gate_selftest_case "$want" plant_value_channel_bracket
  gate_selftest_case "$want" plant_lifetime_beside_compound
  gate_selftest_case "$want" plant_relaxed_beside_compound
  gate_selftest_case "$want" plant_real_rs_signature
  gate_exact_skip_selftest "$want"
  gate_selftest_case "no longer in crates/geom-core/src/real.rs verbatim" plant_real_rs_alias_redefined
  gate_selftest_case "$want" plant_dual_equivalent_spelling
  gate_selftest_case "can no longer see the roster entry" plant_alias_declaration_gone_silent
  gate_selftest_case "is not on this gate's alias roster" plant_alias_renamed
  gate_selftest_case "is not on this gate's alias roster" plant_new_alias_marked
  gate_selftest_case "is not on this gate's alias roster" plant_bracket_only_alias_marked
  gate_selftest_case "$want" plant_alias_declaration_moved
  gate_selftest_case "FILE NOT IN THE TREE" plant_roster_file_gone
  gate_selftest_case "crates/topo/src/boxes.rs:x.rs:1" plant_colon_path_beside_entry
  gate_selftest_case "crates/topo/src/boolean/a:Bounds.rs:1" plant_colon_path_compound_bound
  gate_selftest_case "$want" plant_unmarked_beside_marked
  gate_selftest_case --also "a marker no site's walk reaches" "$want" plant_marker_beyond_a_blank_line
  gate_selftest_case "a marker no site's walk reaches" plant_marker_stale
  gate_selftest_case "class convenient is not a ruling" plant_marker_unknown_class
  gate_selftest_case "driver with no reason" plant_marker_empty_reason
  gate_selftest_case "driver with no reason" plant_marker_class_alone
  gate_selftest_case "does not parse as" plant_marker_malformed
  gate_selftest_passes "a sole bracket bound in its fn, path-qualified, struct and trait-generic forms" \
    plant_sole_bracket_bounds
  gate_selftest_passes "Certifies with no bracket door beside it: sole, beside a decision bound, in a where clause, on a struct and as a supertrait" \
    plant_certifies_without_a_bracket_door
  gate_selftest_passes "a sole bracket bound in a where clause, two parameters bounded one each, and a wrapper type bounded beside its own parameter" \
    plant_where_clause_near_misses
  gate_selftest_passes "a value channel bracketed where nothing else is asked of its scalar" \
    plant_value_channel_bracket_alone
  gate_selftest_passes "a bracket bound beside a lifetime, which is not a bound term" \
    plant_lifetime_bound_sole
  gate_selftest_passes "a bracket bound beside a relaxed ?Sized bound, which is not a bound term either" \
    plant_relaxed_bound_sole
  gate_selftest_passes "a rostered declaration in the multi-line where block rustfmt converges on, which the census reads" \
    plant_alias_declaration_rustfmt_block
  gate_selftest_passes "the spelling in a trailing comment, a block comment and a string literal" \
    plant_spelling_in_comments_and_literals
  gate_selftest_passes "an alias DECLARATION in its rostered home plus its unmarked uses (KNOWN GAP 3, measured)" \
    plant_alias_uses_invisible
  gate_selftest_passes "a trait generic over a sole bracket bound, unmarked, which neither the marker check nor the census may read as a declaration" \
    plant_trait_generic_sole_bracket
  gate_selftest_passes "a marker above its site, between a doc comment and an attribute and wrapped, trailing its site, over a multi-line where signature, and on a test row" \
    plant_marker_forms
  gate_selftest_passes "a second compound bound inside a statement that already carries a marker (KNOWN GAP 6, measured)" \
    plant_second_bound_on_one_record
  gate_selftest_passes "a SOLE bracket bound in a file whose path carries a colon and ends in a bracket door's name, where a text half cut at the first colon hands the path itself to the walk" \
    plant_colon_path_sole_bound
  printf '%s selftest OK: passes a clean fixture (the rostered declarations, each marked), `Certifies` wherever no bracket door stands beside it (and fires where one does), and a sole bracket bound as a fn, a path-qualified fn, a struct, and a trait generic over one -- bare, nested two deep, and beside an `Fn(..) -> ..` parameter in both orders; fires as an UNMARKED site on both operand orders of Decide+Bounds, of Decide+CertifiedBounds and of Decide+CertifiedEnclosure, on the same obligation spelled with no plus at all -- repeated on one parameter in a where clause, split between the generic list and the where clause, and broken across lines -- on a wrapper type that decides and reads brackets in its own where clause, on that same obligation written beside a lifetime and beside a relaxed ?Sized bound, neither of which is a bound term, on a path-qualified alias after the plus, on Bounds- and Enclosure-shaped alias names not in the tree today, on all three one-line spellings of a non-Bounds-named alias DECLARATION (pair, sole supertrait, where-clause) and on the multi-line `where` block rustfmt converges on from the third, on a compound bound in real.rs beside the skipped definition lines, on real.rs redefining the alias to carry Decide (through gate_exact_skip_subject), on the equivalent spelling of dual.rs Bounds impl (GAP 2), on a second compound statement beside a marked one, on a site whose marker a blank line parts from it (and on that marker, stale), and on a compound bound in a colon-carrying path, named whole -- beside a marked file whose path it begins with, and ending in a bracket door name; fires on a marker no site reaches, a marker whose class names no ruling, one with an empty reason in both spellings, and one that does not parse; fires, through the ALIAS ROSTER, on a rostered declaration going quiet where it stands (its name pasted by a macro, which is what GAP 4 keeps), on the same declaration renamed (both halves of one diagnosis), on a new alias -- compound OR bracket-only -- minted and marked, where the marker check is silent, and on a roster entry whose file is no longer in the tree; passes the spelling written into a trailing comment, a block comment and a string literal, a bracket bound beside a lifetime and one beside a ?Sized, which are SOLE bounds because neither is a bound term, a trait generic over a sole bracket bound, a sole bracket bound in a where clause, two parameters bounded one each, a wrapper type bounded beside its own parameter, a rostered declaration reformatted into the rustfmt where block, which the census still reads, each form a marker takes (above its site, between a doc comment and an attribute and wrapped, trailing, over a multi-line where signature, on a test row), a second bound inside an already-marked statement, which is what a per-statement marker cannot see (KNOWN GAP 6), a SOLE bracket bound in a colon-carrying path that ends in a bracket door name, and KNOWN GAP 3 itself -- the alias declaration in its rostered home beside its unmarked uses, which this gate cannot see and does not claim to; and it stays RED, with a diagnosis, when `grep` itself cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
