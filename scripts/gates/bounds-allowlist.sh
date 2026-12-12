#!/usr/bin/env bash
# bounds-allowlist.sh — the compound `…Bounds`/`…Enclosure` bound gate.
# ONE home for the FILE LIST; ci.yml's `lint` job runs every gate in this directory.
#
# THE REASONS ARE NOT HERE, AND ARE NOT RESTATED HERE. The scope rule
# (a bound states which scalars the code means something at; excluding
# a scalar is free; what needs an entry is a bracket read in code that
# also decides), the "brackets never decide" clause that is weighed
# BEFORE any necessity argument, and the necessity standard — show that
# the bracket READ is necessary and that it decides nothing, an
# argument that a bound compiles or that a tighter one breaks a caller
# not being the argument the rule asks for — are stated at
# geom-core/src/real.rs's `Bounds` scope rule. The ratified seams are one
# entry per ratification in its `bounds_allowlist` module, and every
# entry in the FILE LIST below cites the ratification that earned it by
# the RULING'S NAME — its label, its date, or both, whichever names the entry. MOST of
# the ratifications record no date at their own home; there the label is
# the whole name, and it is what a reader greps. A name is what survives
# a move that a line number would not. A new file writing a compound
# bound fails here until it is ratified into that rule AND cited into the
# list below.
#
# THE GATE FIRES ON A SPELLING, NOT ON A READ. The rule asks an entry of
# "a bracket read in code that also decides". What this instrument can
# see is a bracket DOOR beside another bound term on one parameter: it
# does not read bodies, so it fires on a function that names the pair
# only to call one that does, and a pin moves when such a function
# gains the name. Several comments below say of a counted bound that it
# "reads no bracket": that is the argument for the pin, made by a
# reader of the file, and no check here stands behind it. The rule's
# text is not to be read as claiming the gate checks reads.
#
# NOTHING CHECKS THAT CITATION, and the ledger says the same of itself
# (`real.rs`: "New entries are appended here, and nothing checks that").
# An entry naming a ratification that does not exist, or naming the
# wrong one, reds nothing here or anywhere. What IS checked is only that
# the entry HAS a ruling field (`gate_allowlist_wellformed`), which is a
# check on the shape and not on the citation: the correspondence itself
# is kept by hand, exactly like the ratifications it points at. Said out loud for the reason `real.rs` says the
# matching thing about `verbs/run.rs`'s abstention: so nobody reads this
# instrument as stronger than it is.
#
# TWO of the list's rulings cite a ratification that is NOT in that
# ledger, and the two are homed differently rather than alike.
# `crates/verbs/src/run.rs`'s SEAT-4 is in `real.rs` as well — inside the
# `Bounds` trait's OWN doc, above the `bounds_allowlist` module that
# holds the rest. `profile/src/path/arc_fillet.rs`'s LIB-G2 LB3 is not in
# `real.rs` at all: it is in that file's own module docs, beside the
# `fillet_select` rule it rests on. The axis is WHICH HOME, not
# in-or-out of one file.
#
# WHAT THIS FILE IS THE ONE HOME FOR — three properties of the
# INSTRUMENT, which no ledger entry states:
#
# 1. THE LIST IS PER FILE, AND `…Enclosure` NAMES RIDE IT. WHY a name
#    ending in `Enclosure` is read exactly as one ending in `Bounds` is
#    DUAL-DESIGN DL4's argument; not restated here. What has no other
#    home is the RIDE-ALONG CONSEQUENCE of putting both suffixes against
#    this one list: a file ratified for its `Bounds` compounds is thereby
#    exempt for `CertifiedEnclosure` compounds too — a new
#    `Decide + CertifiedEnclosure` inside an allowlisted file rides that
#    file's ratification and never fires here, up to the count its
#    entry pins. The granularity is per FILE
#    and stays there: separating one ratified bound from another needs
#    each hit's ENCLOSING ITEM, which is a parser and not a grep, so
#    what a per-file entry can hold is a COUNT. That is the settled
#    cost and its residue, written at KNOWN GAP 6.
# 2. A CRATE THE RULE NAMES IS NOT A FILTER. The 2026-07-29 amendment
#    licenses `crates/bvh/` — C10 spatial-index driver code — to write
#    `T: Decide + Bounds`, and the crate has no entry below, so the
#    compound form fires there. That absence is deliberate: bvh writes
#    a bracket bound at exactly ONE site today and it is the SOLE form
#    (`bvh/src/aabb.rs`'s `from_points`) — the form this gate must NOT
#    fire on, watched instead by geom-core/tests/bounds_census.rs's
#    roster — an entry is owed by the first file that writes the
#    compound one, and until then the red is what puts the amendment's
#    driver-code scope in front of whoever writes it. A crate-wide
#    entry would exempt files that do not exist yet.
#
#    THAT RED WOULD BE FALSE, and the cost is recorded here rather than
#    discovered: the construct it lands on is one the 2026-07-29
#    amendment ALREADY ratified, so this gate's own message — *ratify
#    before allowlisting* — would be wrong about it. What is owed there
#    is an ENTRY, not a ratification. `lib.sh`'s warning applies at full
#    strength (a false red "is a nudge toward the allowlist rather than
#    the fix"), and the disposition stands anyway, with its price paid
#    in one red on the first bvh file that writes the compound form.
# 3. THE DEFINITION SKIP IS EXACT TEXT AT ONE PATH, and the two halves
#    of that are held by two different guards. The PATH is the skip's
#    own anchor: the two `CertifiedBounds` definition lines are exempt
#    in `real.rs` and nowhere else, so the same definition written into
#    any other crate is an ordinary scan hit and a moved `real.rs` reds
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
#    is at that function.
#
# WHAT THE MATCHER IS RUN OVER is `lib.sh`'s shared CODE-ONLY view, never
# the raw file. Comment text and string-literal bodies are blanked before
# the regex sees a line, so a trailing `// … Decide + Bounds …`, a
# one-line `/* … */`, and the spelling inside a `&str` are all invisible
# to it — each planted below as a must-NOT-fire case, because
# `\w*Bounds` makes this gate's false-positive surface grow with every
# alias in the tree and an unearned red is a nudge toward the allowlist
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
# no entry here. BESIDE a bracket door it is a second bound term like
# any other, and a deciding one (`Decide` is its supertrait):
# `T: Certifies + Bounds` and `T: Certifies + CertifiedBounds` fire, and
# a ratified file's pin counts them. A sole bracket door stays sole by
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
#     impl<T> Bounds for Dual<T> where Self: Real, T: Bounds
#
# and, because `impl<T: KinkJacobian> Real for Dual<T>`, that is
# semantically `impl<T: Bounds + KinkJacobian> Bounds for Dual<T>` — a
# compound bound in a file this allowlist does not name. Written in the
# equivalent form it FIRES (planted below, so the evasion is a pinned
# fact rather than a claim). On the RULE's own words the impl is fine:
# `KinkJacobian` is neither an evaluation nor a decision parameter, so
# the pairing this gate exists to catch — a parameter that DECIDES and
# has also been handed bracket extraction — is not what is written
# there. So this is the sanctioned spelling of that one impl, declared
# here rather than left to read as "satisfied by construction": it is
# satisfied by the RULE, and it evades the GREP. A second use of the
# supertrait spelling to dodge this gate is a violation; ratify it here
# first, exactly as a file entry would be.
#
# KNOWN GAP 3, AND THE USES STAY OPEN: a compound bound given a NAME is
# invisible at its USE sites. arc_fillet.rs declares
# `trait ArcCarrierScalar: Decide + Bounds`; the DECLARATION fires and is
# ratified by that file's entry below, while the uses of the name in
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
# files and allowlisting them, the cry-wolf-then-allowlist outcome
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
# declaration in its ratified home and the three use shapes family.rs
# actually writes in a file that is NOT ratified, and requires this gate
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
# KNOWN GAP 6, NARROWED TO WHAT A COUNT CANNOT SEE. Every entry below is
# a PATH, while the ratification each one cites is per-seam and often
# per-function, so an entry cannot say WHICH bounds its file is ratified
# for — only how many. Each entry therefore PINS ITS FILE'S COUNT OF
# MATCHER OCCURRENCES, and the gate re-derives that count on every run:
# a ratified file that gains or loses one reds with the ratification
# named, so a second bound no longer inherits the first one's argument
# in silence.
#
# OCCURRENCES AND NOT RECORDS, because a record is a STATEMENT and a
# statement holds more than one bound: `fn f<T: Decide + Bounds, U:
# Decide + CertifiedBounds>` is one record and two bounds, and a pin on
# records would take the second one for free — the very ride-along this
# pin exists to refuse, arriving inside a signature instead of on a new
# one. So the reading is the number of `…Bounds`/`…Enclosure` doors
# standing in a COMPOUND GROUP on a record, or ONE where the record is
# caught only as a trait declaration. It is the matcher's own reading
# counted by the matcher itself — `gate_bound_reader`'s `count` mode —
# and not a second matcher beside it, which is what a separate regex
# for the count would be.
#
# THE PINS GUARD NEITHER THE GROUPING NOR THE DECLARATION TEST, because
# both have zero population in the 26 files. Every live occurrence is a
# `+`-adjacent bound in ONE bound list, and every live declaration is
# also a compound bound on its own record: mutate the grouping to one
# group per bound list, or stop letting a declaration make a record a
# hit and an occurrence, and this tree still reads 26 files and 183
# occurrences. The FIXTURES are the whole guard for both --
# `plant_where_clause_pair` and `plant_generic_list_and_where` for the
# grouping, and `plant_sole_supertrait_alias`, `plant_where_self_alias`,
# `plant_rustfmt_where_block` and `plant_alias_declaration_rustfmt_block`
# for the declaration test. Delete a fixture here and nothing else
# notices.
#
# THE READING IS NOT "HOW MANY BOUNDS", and the difference is stated
# rather than left to surprise: `T: Decide + Bounds + CertifiedEnclosure`
# is ONE parameter's bound and TWO occurrences, so a three-term seam
# counts two. That is stable and re-derived, which is all a pin needs;
# what it is NOT is a budget on bounds.
#
# What the count cannot see is the SUBSTITUTION — one ratified bound
# replaced by an unrelated one at the same count — and item 1's
# `CertifiedEnclosure` ride-along arriving in PLACE of a `Bounds` compound rather
# than beside it. Separating those needs a per-SYMBOL entry, which needs
# each hit's enclosing item, which is a parser and not a grep. The same
# class on the sibling list is `interval-square-allowlist.sh`'s KNOWN
# GAP 4, and it is not closed there.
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
# gate decides about a record — the diagnosis column and both halves of
# the reader's split — goes through that reading, so the cost lands in
# two places, neither of them a scan hit going quiet:
#
#   * THE DIAGNOSIS NAMES THE WRONG FILE. `…/boxes.rs:12:x.rs` reads as
#     `…/boxes.rs`, which is an allowlist entry: the record is exempt
#     from the scan AND counted into that entry's pin, so the pin moves
#     and reds naming `boxes.rs` -- the entry, not the file that gained
#     the bound. The exemption and the count stay in step (they are one
#     anchor); what is lost is the name in the message.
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

# THE FILE LIST, one entry per ratified file: PATH, the COUNT of
# matcher OCCURRENCES that file carries, and the RULING that ratified
# it. An entry with no ruling to name is not an entry yet, and
# `gate_allowlist_wellformed` refuses one before any scan runs, so that
# sentence has a check behind it rather than being a convention.
#
# THE COUNT IS A READING, NOT A BUDGET, and it is re-derived on every
# run and compared with the pin (KNOWN GAP 6, where what it counts and
# what it does not are stated). The entry is per FILE and the argument
# that earned it is per SEAM, so the number is the only part of "which
# bounds are ratified here" a grep can hold: it fires when a ratified
# file gains an occurrence, and when it loses one, because an entry
# claiming a seam the file no longer carries is as stale as one
# covering a seam nobody argued. Neither direction is answered by
# editing the number — the seam is re-argued at `real.rs`'s
# `bounds_allowlist` (or at whichever home the entry's ruling names),
# and the pin moves in the change that carries the argument.
BOUNDS_ALLOWLIST=(
  # 2026-07-29 (M5 PR 8), the driver amendment: the boolean-sweep and
  # evaluation-service seams, and `separation` under the same entry.
  # boxes.rs's two are the box builders (`face_box`, `edge_box`), each
  # its cover's bracketed box; its point read needs no `Bounds`.
  'crates/topo/src/boxes.rs 2 2026-07-29 (M5 PR 8), the driver amendment'
  # carrier_touch.rs's three and face_reading.rs's seven are the crossing
  # layer's touch reading (SPLICE 8039: the off-face reading's one walk
  # is carrier_touch's, `Walk`, and its `off_face` is the face reading's
  # window reader; the edge prune stays in carrier_touch, which names the
  # splitting engine's distance floor at its base count,
  # `engine-leaves.sh`): `off_face` and `Walk`, the subdivision
  # driver (a piece's half-length bracket stops the bisection at the
  # tangency floor), and `edge_clear_of_ball`, which prunes a boundary
  # edge by its certified box against the touch's ball before deciding a
  # distance bound (a box miss is a terminal clear, the disjointness
  # direction #571 allows); and `ball_off_face` and its boundary half
  # `ball_clear_of_boundary`, which call it, `cluster_off_face`,
  # `window_off_face`, `joined_on_face` and its walk `walk_joined` (which
  # call `Walk::read_run`) and `face_crossings`, which carry the bound to
  # call them and order a
  # `Through` apex among the found meetings by their parameters'
  # brackets' upper ends (an order of points `cross` already placed
  # apart, read for position only). The bound is not a certifying one: the public
  # boolean builds at a dual (`crates/topo/tests/inside_out_operand.rs`),
  # where these reads prune and stop a bisection on the base scalar's
  # brackets (`real.rs`'s entry).
  'crates/topo/src/boolean/carrier_touch.rs 3 2026-07-29 (M5 PR 8), the driver amendment'
  # The joined end's `run_clear_of_boundary` and its generic ball
  # `ball_clear_at` read no bracket: the run is on the value channel, and
  # its ball reads each edge's box by `Margin::less` and then its arc's
  # distance floor.
  'crates/topo/src/boolean/face_reading.rs 7 2026-07-29 (M5 PR 8), the driver amendment'
  # mod.rs's four are the reduction's doors: `boolean_reduce`, the
  # strategy driver it and the ops call (`boolean_reduce_declared_strategy`),
  # and the two trace doors (`sweep_traces`, `sweep_traces_with_pad`).
  # Each sweeps through the certified face boxes the driver reads. The
  # fifth, `boolean_reduce_declared`, went with the declaration channel
  # (INTENT stage 4 F), its body now `boolean_reduce`'s.
  'crates/topo/src/boolean/mod.rs 4 2026-07-29 (M5 PR 8), the driver amendment'
  # glue.rs's three are the glue door's box sweep, the amendment's
  # funnel shape: `overlapping_pairs` builds each face's certified box
  # (`boxes::face_box`) and walks the box-overlapping cross pairs, and
  # its two readers carry the bound to call it: `decided_declarations`,
  # which hands each pair to the carrier ladder, and `section_door`,
  # which builds the operation's section table and reads the cylinder
  # pairs' crossing. None
  # reads a bracket of its own beyond the box builders'.
  'crates/topo/src/boolean/glue.rs 3 2026-07-29 (M5 PR 8), the driver amendment'
  # ops.rs's no-crossings extent checks and its crossings-path guard
  # are one driver seam: each reads the certified face boxes the sweep
  # built and decides on them, the amendment's funnel shape. Its
  # members, by what they do (the pin below counts them; this list
  # names them and keeps no sum):
  # - the public and pipeline doors: `union`, `intersect`, `subtract`
  #   and `boolean_op_with`, `boolean_door` (the front door's
  #   body, split from `boolean_op_with` so the door can time and meter
  #   the call around it), `boolean_op_given` (that body with a fold
  #   step's given pairs, which the n-ary door calls), `boolean_placed`
  #   (the pair door over placed operands, fork 288 stage 1, which
  #   `boolean_op_with` is with no motion), `boolean_pipeline` and
  #   `through_the_join`;
  # - the section certificate (the section-certificate unit):
  #   `section_pairs`, the scan over box-overlapping pairs, and its
  #   callers split so each path and its test door read one walk:
  #   `interior_loop_verdict` and `crossings_section_pairs` (crossings),
  #   `section_extent_pass`, `fallback_section_pairs` and
  #   `no_crossings_pass` (no crossings: the extent scan, then the
  #   section pass);
  # - the extent scan, `sphere_extent_scan`, and what rides its seam:
  #   `face_rows` (each face's certified box, built once), `walk_pairs`
  #   (the one walker over box-overlapping row pairs), `pair_verdict`
  #   (the per-pair rule's driver, which builds the pair's reach from
  #   the two boxes), `sphere_faces_apart` (the face-scoped reading of a
  #   crossing or touching sphere pair) and `face_boundary_meets` (the
  #   edge boxes of one face against a region, the plane arm's
  #   whole-circle membership);
  # - the result gate's box read (the finished-body door, PR 3987):
  #   `gate`, which sorts the result into pieces through each face's
  #   certified box before tier 3 finishes it, and `fallback` and
  #   `finish_fallback`, the fallback sites that hand it a result;
  # - ∖'s reading of its operand's coincident edges through
  #   `census::collinear_overlaps`: `coincident_wedges_disjoint` (the
  #   seamed result's lines) and `no_unjoined_coincidence` (the fallbacks').
  # Most of these forward and read no bracket of their own; without
  # `Bounds` their calls do not compile. `section_cert.rs` itself, the
  # classifier and the per-pair rule, reads no box and carries no
  # compound bound, and `section_report` runs at `f64` only.
  # `section_extent_pass` left the seam: it reads the verdicts
  # `no_crossings_pass` hands it, no body and no box, so it carries no
  # bound. 26 − 1 = 25.
  'crates/topo/src/boolean/ops.rs 25 2026-07-29 (M5 PR 8), the driver amendment'
  # reduce.rs's four are the sweep's own doors (`first_unsupported_pair`,
  # `gate_operand_pairs`, `face_tree`, `sweep_direction`); the fifth,
  # `sweep_and_settle`, is the one driver every boolean sweeps through,
  # and rides the same seam: it forwards to `sweep_direction` twice and
  # reads no bracket of its own (`Decide` alone does not compile there).
  # Six more ride to the touch reading the same way: `curved_face_arm`,
  # `wall_crossing`, `span_verdict` (the one event reading both lanes
  # take), `settle_deferred`, and the spline span's `spline_verdict` and
  # its curved lane `spline_wall_event`, to
  # `face_reading::face_crossings`; none reads a bracket of its own
  # (without `Bounds` those calls do not compile). 5 + 6 = 11, and one
  # test row's generic reader (`end_rule_rows::…_reads_at_a_dual_as_its_base_build`),
  # which builds the same fixture at `f64` and `Dual64` and calls
  # `spline_verdict`: 12.
  'crates/topo/src/boolean/reduce.rs 12 2026-07-29 (M5 PR 8), the driver amendment'
  # nary.rs's two are `nary_boolean`, the n-ary union and intersect,
  # and `run_members`, its body: it reads each member's box through
  # `Separation::of` and runs every judgement and fold step through the
  # boolean door (`boolean_op_given`), and neither reads a bracket of its
  # own. It is the fold `editor-core`'s `wire_combine` ran under the same
  # amendment, moved into the kernel
  # (`work/flush/a-glue-verdict-is-not-bound-to-the-bodies-it-judged.md`).
  # The third is `nary_boolean_apart`, `nary_boolean` with the member
  # pairs a placement's separation certificate certifies apart: it
  # forwards to `run_members` with those pairs and reads no bracket of
  # its own. The fourth is `cut_by_material`, a cut whose tool's solids
  # rest on each other (`crates/topo/README.md`, `[topo.cut-material]`):
  # it runs the tool's fold through `run_members` and the cut through the
  # boolean door (`boolean_op_given`), and reads no bracket of its own
  # (without `Bounds` neither call compiles). 3 + 1 = 4. The fifth is
  # `nary_placed`, the n-ary door over placed members (fork 288 stage 1),
  # which `nary_boolean_apart` now is with no motion: it takes each
  # member into the computing frame (`Placed::taken`) and runs
  # `run_members` over them, and reads no bracket of its own. 4 + 1 = 5.
  # The sixth is `tool_material`, `cut_by_material`'s first half split
  # out so a cut's refusal and the tests read the same material: it runs
  # the tool's fold through `run_members` and reads no bracket of its
  # own; `cut_by_material` keeps the cut through `boolean_op_given`.
  # 5 + 1 = 6.
  'crates/topo/src/boolean/nary.rs 6 2026-07-29 (M5 PR 8), the driver amendment'
  # `separation.rs` is THREE. The ledger entry enumerates three seams
  # (`Separation::of`, the pair certificate, `image`), and the pair
  # certificate is `Separation::apart`, every pair of placed copies no
  # face reading parts, with `may_meet`, its per-pair step. `Separation`
  # borrows its prototype, so `of`, `apart` and `may_meet` take their
  # bound from the one `impl<'b, T: Decide + Bounds> Separation<'b, T>`
  # line: they read the prototype's face boxes through `image` and the
  # tree `of` built, and neither reads a bracket of its own (the face
  # reading behind a box overlap, `census::faces_apart`, is
  # `T: Decide`). `image` is the second line. The third,
  # `SolidSeparation`'s impl (`of`, `certify`), is argued in that
  # struct's own doc as INHERITANCE from the sibling door — a
  # dual-admission argument, not the necessity standard the ledger asks
  # for — so its ledger row is owed and the entry says so rather than
  # letting the count read as ratified by a ruling that does not mention
  # it.
  "crates/topo/src/separation.rs 3 2026-07-29 (M5 PR 8) for three of them; the third line (SolidSeparation's impl) rests on SolidSeparation's own doc and OWES a ledger row"
  'crates/editor-core/src/eval/mod.rs 7 2026-07-29 (M5 PR 8), the driver amendment'
  # 15 -> 16: `wire_shell` joined its nine sibling lowerings on the
  # same header. The shell's seat door stopped being a trait method
  # of its own and became `Verb::run_shell` on the seat's general
  # `impl` block, whose header is `Decide + Bounds + AtRestPolicy`
  # — the header every other verb
  # in this file already reaches through, ratified for the same
  # seam. The added occurrence is the caller spelling that header,
  # not a new bracket read: nothing in `wire_shell` reads a bound.
  # 17 -> 14: the loft section seam left. `section_of`, `wire_loft`
  # and `wire_sweep` spelled `Decide + Bounds + SectionScalar`; a loft
  # now reads its sections' profile values
  # (`a-loft-is-the-nominal-surface-in-every-generic-lane`), and none of
  # the three read a bound, so the headers go with the seam.
  # 14 -> 17: `−` and `∩` distribute over `⊔` (D′3,
  # `eval/wire/distribute.rs`). The subtract's and the union's
  # lowerings each split in two around the per-piece recursion:
  # `wire_subtract` calls `subtract_from`, and `wire_combine` calls
  # `combine_members`, which calls `fold_members`. The three new
  # headers are the boolean lane's own, ratified for the sweep's BVH
  # brackets, and each is a caller spelling the pair verb's header
  # (`run_pair`); none of them reads a bound.
  # wire.rs 17 -> 16 (ONEHOME, finished-body doors): `finished_operand`,
  # the consumer re-gate, is deleted with its bound; no seam moved.
  'crates/editor-core/src/eval/wire.rs 16 2026-07-29 (M5 PR 8), the driver amendment'
  # M5 PR 11, the certified-quadrature plumbing.
  #
  # 19 -> 23 (TRIM-2 PR-1, the trimmed-region quadrature). The seam is
  # `quad_lane`, and its own module doc states the invariant the count
  # stands in for: the module is the certified lanes' plumbing, every
  # signature in it is `Decide + Bounds + CertifiedEnclosure`, and no
  # `Dual` implements the third — so the module stays uninstantiable at
  # a dual whether or not the lane is compiled. The two sites added are
  # inside that invariant, not beside it:
  #
  #   - `trimmed_face` is the trimmed lane's ASSEMBLER, the exact
  #     sibling of `nurbs_face` which this entry already ratifies. It
  #     reads stored pcurve caches and certificates channel by channel
  #     into ring brackets and hands them to
  #     `geom_brep::props::quad::trimmed_patch_face_rounds`; that is the
  #     same read of the same scalars for the same reason `nurbs_face`
  #     was argued for, on a face whose trim region is not a rectangle.
  #   - `carrier_metric_length` is an EXTRACTION, not a new bound: the
  #     metric-length bound it computes was written inline inside
  #     `nurbs_face` under this entry's own count, and it moved into a
  #     function because the trimmed lane needs the identical bound and
  #     two spellings of it would be two things to keep equal.
  #
  # Neither reaches past the seam: no new public door, no new
  # instantiation site, and the `Bounds` reads are `from_certified` on
  # scalars the quadrature already consumed.
  # 27 -> 28: `ShellDoor`'s constructor block (`Decide +
  # CertifiedBounds + AtRestPolicy`). It is `QuadLane::certified`'s
  # header one line up, for the same reason and over the same
  # seam: the bound is the certification RIGHT the door's value
  # stands for, so the type cannot be written at a scalar without
  # it, and no bracket is read here — the door holds a function
  # pointer and hands its arguments on.
  # The count includes `wiring_rows::holds_the_certified_shell_door`,
  # the shell door's pointer-identity helper (`CertifiedBounds +
  # AtRestPolicy`), for the reason `holds_the_certified_quadrature`'s
  # header a few lines up is under it: it forms
  # `ShellDoor::<T>::certified()` at each certifying scalar, so it
  # restates that constructor's bound (its `Decide` implied by
  # `AtRestPolicy`) and nothing wider, in a `#[cfg(test)]` module that
  # reads no bracket.
  # 29 -> 23 (ATREST-3): the sign-level walk stopped being a
  # certified-only door. It takes the caller's lane as an argument, as
  # the reporting walk always has, so its header (`sign_walk`, was
  # `sign_certified`) and `SignCertificate`'s two impl headers (`Debug`
  # and the inherent block) are plain `Decide`: a `_structural`
  # certificate is continued with the closed form it was derived
  # through, and no bracket is read on either path. `certified_hook`
  # went with it — `QuadLane` now holds the windowed entry itself — and
  # so did `quad_lane::cut_face` (`Decide + Bounds + CertifiedEnclosure`,
  # two occurrences), whose body is `QuadLane::cut_face`'s reading of
  # that one pointer over the whole schedule. The seam itself is
  # unmoved: `QuadLane::certified` and the `quad_lane` module still
  # carry the certification right, at the same headers.
  # 23 -> 9 + 14: `quad_lane` lives in its own file,
  # `props/quad_lane.rs`, and its fourteen occurrences are there under
  # the same ruling; `props.rs` keeps the assemblers, `QuadLane`,
  # `ShellDoor` and the wiring rows.
  # 9 -> 11 (FLUX F1, Ev's decision on PR 4822): `mass_properties` and
  # `classify_shells` take a finished body (`&AtRestBody`), and the
  # walks they ran move beneath them, unchanged, as `raw_door`'s
  # `measure_body` and `classify_body` (`Decide + CertifiedBounds`, one
  # each). They are the same door at the same scalars: the typed door
  # calls each, and the only other way out of the crate is
  # `topo::test_support`'s re-exports (the raw door and the transitional
  # alias), which carry this seam's bound unrestated.
  # 11 -> 12 (FLUX F1's review, PR 5590): `classify_shells_of`, the
  # restricted door, takes a finished body too, and its walk moves
  # beneath it as `raw_door::classify_body_of` (`Decide +
  # CertifiedBounds`), the same certified lane `classify_shells_through`
  # reads; the `_structural` twins it moved with are plain `Decide`.
  # 12 -> 13 (QUAD measure door unit C, PR 5741): `SignCertificate::measure`
  # is the door at `Decide + Bounds`. A deciding predicate the walk runs
  # out on is its refusal, and the refusal carries the enclosure's ends
  # read outward (`undecided_refused`, at `T: Bounds` alone): a bracket
  # REPORTED, never branched on. The walk beneath it
  # (`SignCertificate::continued`) stays plain `Decide`.
  # 13 -> 14 (SYMCLEAR): `impl AtRestPolicy for Sym<T>` adds
  # `T: AtRestPolicy` beside its `T: CertifiedBounds`, so the symbolic
  # arm of `clearance_lane` answers exactly where its base scalar's
  # does. It asks the base's policy and reads no bracket.
  # props.rs 14 -> 11 (ONEHOME, finished-body doors): `mass_properties`,
  # `classify_shells` and `classify_shells_of` take the scalar's finished
  # body (`F: FinishedBody`), so their `Decide + CertifiedBounds` is now
  # `F::Scalar: CertifiedBounds` in a `where` clause: the same certified
  # seam, named on the finished body's scalar.
  # props.rs 11 -> 14 (the lanes over `Certifies`): the three
  # finished-body doors above name `CertifiedPolicy` beside their
  # `F::Scalar: CertifiedBounds`, so a sole bracket door became the
  # compound of the door each calls (`measure_body`, `classify_body`,
  # `classify_body_of`). `CertifiedPolicy` is what says the lane a
  # certified door names (`QuadLane::certified`) is the lane the walk's
  # certificate holds (`AtRestPolicy::QuadLane`). None reads a bracket.
  # The lane constructors and the doors that were `Decide +
  # CertifiedBounds` now write `Certifies` or `CertifiedPolicy` in
  # `Decide`'s place, at the same count.
  # props.rs 16 -> 17 -> 16: PR 7772's `certified_spline_face_crossings`
  # retires with the policy's spline reader: the curve × face table reads
  # a spline span against an analytic face at every deciding scalar, so
  # no door hands a reader in (INSIDE, the face door's spline arm).
  # props.rs 16 -> 20: the whole-surface resolution (`[tolerance.measure]`,
  # `[ev]` PR 6102): `whole_width_len`, `resolution_stop`,
  # `resolution_walk` and `measure_to` read the fold's area enclosure at
  # the scalar's bounds, where the per-face meter read each lane's
  # interval; every caller is a certified door's walk or test vocabulary,
  # the same plumbing.
  'crates/topo/src/props.rs 20 M5 PR 11, the certified-quadrature plumbing'
  # quad_lane.rs 14 -> 15: `closed_form` re-derives a closed-form
  # face's flux at the interval scalar, lifting the face's geometry
  # through `Interval::from_certified` (`Decide + CertifiedBounds`), and
  # a certified read decides on the bracket it returns. That is a
  # certification act, which is this seam's right:
  # the function is reached only through `QuadLane::certified`'s second
  # field, the same door `cut_face_rounds` is, so it is never formed at
  # a dual.
  # 15 -> 16: `spiric_face` assembles a spiric-bounded plane cap or
  # torus wall for `geom_brep::props::spiric`, lifting the face's loops,
  # lifted images and envelopes through `Interval::from_certified`
  # (`Decide + CertifiedBounds`). It is reached only from
  # `cut_face_rounds`, under `QuadLane::certified`'s first field, so it
  # is the same plumbing at the same door and is never formed at a
  # dual; it reads no bracket of `T` itself.
  # 16 -> 18: `cut_face_lane` (`Decide + Bounds + CertifiedEnclosure`,
  # two occurrences) is `cut_face_rounds`' body with the caller's
  # per-round question handed in: the lanes no longer read the
  # reporting target, so `cut_face_rounds` is now the interim adapter
  # that asks it and `cut_face_lane` the dispatch it wraps. It is
  # reached only from `cut_face_rounds`, under `QuadLane::certified`'s
  # first field, so it is the same plumbing at the same door and is
  # never formed at a dual.
  # 18 -> 14 (FLUX, PR 5734): `trig_at_start` and `start_point`
  # (`Decide + Bounds + CertifiedEnclosure`, two occurrences each) are
  # gone: the cylinder lane forms each trim end's trig at its parameter
  # (`geom_brep::props::quad::trig_at_limit`) and reads no vertex, and
  # the carrier-kind refusals they carried are `harmonic_carrier`'s, at
  # plain `Decide`.
  # 14 -> 18 (BOXFINISH, the rectangle runs): `trim_rectangle` and
  # `joint_defect` (`Decide + Bounds + CertifiedEnclosure`, two
  # occurrences each) are the rectangle certificate `nurbs_face` reads
  # off its loop's lift: the held values crossed into exact structure
  # and the joint gaps into certification arithmetic, both through
  # `Interval::from_certified`. They are reached only from `nurbs_face`,
  # under `QuadLane::certified`'s first field, so they are the same
  # plumbing at the same door and are never formed at a dual.
  # 18 -> 20 (LATHE, the flipped sphere face): `rotational_face`
  # (`Decide + CertifiedBounds`) is `cut_face_lane`'s rotational arm
  # moved out whole, the one place the face is assembled from its loops
  # (assembled once per reader: check 6's side and check 7's volume
  # each call it, the cost filed at
  # work/lathe/tier3-lane-side-reading-costs-a-second-per-transversal-body.md);
  # `material_sign` (`Decide + CertifiedBounds`) hands
  # that face to `geom_brep::props::quad::rotational_material_sign`, the
  # side check 6 reads where no closed form reads a face's trims. Both
  # lift the face's loops through `Interval::from_certified` and are
  # reached only under `QuadLane::certified`'s fields (`cut_face_rounds`
  # and `material_sign`), so they are the same plumbing at the same
  # door and are never formed at a dual.
  # quad_lane.rs 20 -> 26: the rectangle lane's per-cell door
  # (`cut_face_cells`, `nurbs_face_cells`) and the setup it shares with
  # `nurbs_face` (`rectangle_patch`) carry `nurbs_face`'s own bounds,
  # reached only under `QuadLane::certified`'s `cut_face_cells` field.
  'crates/topo/src/props/quad_lane.rs 26 M5 PR 11, the certified-quadrature plumbing'
  # The clearance engine's door, under the same seam and for the same
  # reason as `QuadLane::certified` (its own ledger paragraph in
  # `real.rs`, after the M5 PR 11 entry): it reads a `Body<T>` at any
  # certifying scalar and lifts every surface, curve and point it reads
  # through `Interval::from_certified`, the certification act this
  # seam's right is; the cells, the enclosures, the funnelled `d − c`
  # and the bracket are interval arithmetic, and no bracket of `T` is
  # branched on. `cell_region.rs` 3: `cell_region` and `station_region`,
  # whose station is placed at `T` by the point-in-face doors and whose
  # ball is lifted, and `lift_boundary`, which lifts the boundary
  # `clear_of_boundary_as` clears (that one now reads only the lift).
  # 3 -> 4 (SYMCLEAR): `cell_region_lifted`, `cell_region`'s body taking
  # the carrier's and the boundary's lifts in hand, so the sweep lifts
  # each window once and places a station at `T` only for a cell
  # already clear of the boundary. `clearance.rs` 10: `Side::windows` (the windows),
  # `window_of`, `boundary_of` and `iso_bounded_domain` (the lifts:
  # the last reads a NURBS face's boundary images at `T` and lifts their
  # ends), `RegionMemo::ask` and
  # `station` (the two doors above, memoized), `Candidate`'s block and
  # `admitted` (a verifier's on-face stations), `Sweep::run` and
  # `min_separation` (the two walks). 10 -> 12 (SYMCLEAR): the door value
  # `ClearanceLane::certified`, whose block forms the four doors above
  # into its fn-pointer fields exactly as `QuadLane::certified` forms
  # `quad_lane`'s, and its wiring helper, as `QuadLane`'s is; neither
  # reads a bracket, so it is the same plumbing at the same door.
  # 12 -> 13 (LOOPS): the two walks share one frontier, and the bound
  # walk's per-pair body moved out of `Sweep::run` into its `Question`
  # impl (`Bound`), which asks the same two doors, `RegionMemo::ask`
  # and the verifier's `Candidate`, that `Sweep::run` asked in place.
  # One walk in two items; no new bracket read.
  # 13 -> 16 (TIGHTEN): the minimum walk decides its cells as the bound
  # walk does. Its `Question` impl (`Bracket`) asks the same two doors,
  # `RegionMemo::ask` and `station`, through `Bracket::outside` and
  # `Bracket::witness`, which the root pass shares; no new bracket read.
  # 16 -> 18 (CLEAR's verdict door): `embedded`, the yes/no door bounded
  # on certification rights, which asks `Side::windows` and `Sweep::run`
  # through `ClearanceLane::certified` and reads its witness off the
  # candidate's already-crossed carriers, and its table helper
  # (`the_verdict_door_on_a_cube`), as the wiring helper is. Neither
  # reads a bracket of `T`: the same plumbing at the same door.
  'crates/topo/src/cell_region.rs 4 M5 PR 11, the certified-quadrature plumbing'
  'crates/topo/src/clearance.rs 18 M5 PR 11, the certified-quadrature plumbing'
  # M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery.
  # 15 -> 17: `chain_turns` is predicate 4's loop moved out of
  # `run_battery_for` whole (its junction-end pick the one bracket read,
  # as before), and `face_clearance_margin` is `face_clearance` with its
  # margin formed by the caller, the door the surgery's strip meter
  # refuses through; both decide only through `classify`.
  # 18 -> 20: `turn_at` picks a fillet overrun's far-band section through
  # `cut_off_section`, which a chain end's cut-off picks its section
  # through too: both reach `cap_transverse`, the cut-off's own
  # kind-picker (`classify` and the ellipse door), and read no bracket of
  # their own.
  # 20 -> 21: `strip_decided` is the support screen's stand-down: which
  # ring pairs the screen leaves to the surgery's strip meter, read
  # through `surgery::strip_reading` (`piece_along` and the reach's
  # `sure`, the reading arm (a) of the ring pass takes) and the
  # topology's own edge fans. It reads no bracket of its own, and its
  # selection only narrows what the screen meters to what the exact
  # meter downstream meters whole.
  # 21 -> 23: `knife_end` (a cusp's or slit's end, under
  # `material_wedge_side`) and `room_at` (`fillet3_knife_room` at a
  # knife, `fillet3_ball_room` at a rim) are the link's reads of its
  # ball's side and existence, the same battery seam as
  # `radius_headroom`: each decides only through `classify`, and reads
  # a bracket only to report a refusal, the classified margin through
  # `classified` (whose `measured` is the payload read) and the request
  # radius through `.lo()` for `KnifeRefusal::NoRoom` and
  # `BlendError::BallDoesNotFit`. The next tighter
  # bound, `Decide` alone, fails there: `classified` takes `T: Bounds`.
  # Neither picks anything from a bracket.
  # 23 -> 24: `chain_apart`, which takes from the support
  # screen the pairs of one chain's links joined by a run turning
  # less than a half turn. Its one bracket read, `(sum - π).hi() < 0`, is
  # a SELECTION that only narrows the screen: a sum not certainly below
  # the half turn leaves the pair screened as before, the conservative
  # reading. `Decide` alone has no bracket to read.
  # 24 -> 25: `mixed_corner_square`, the all-three mixed corner's
  # admission, which asks `cap_transverse` whether `E` is square to the
  # odd edge: the battery's own end-section decision at this seam, made
  # through `classify`. It reads no bracket of its own; the bound is
  # `cap_transverse`'s.
  # 25 -> 23: the link's wedge is read by the edge's wedge fold
  # (`topo::edge_wedge`), so `wedge_at` and `knife_end` and their bounds
  # are gone; no bound was added.
  # 23 -> 22: `corner_config` is gone. Its valence check was dead behind
  # `corner_at`'s own mint, and its body only delegated to
  # `corner_independence`, which takes `Decide` alone, so it read no
  # bracket of its own; no bound was added.
  # 22 -> 21: `support_coaxiality` reads the margin its refusal carries
  # off `classify_reported`'s report instead of `measured`, so it takes
  # `Decide` alone; no bound was added.
  # 21 -> 20: `mixed_corner_square` decides `E`'s tilt through
  # `cap_departure` (`classify_reported`, `Decide` alone) and carries
  # that report, instead of asking `cap_transverse` for an ellipse it
  # only refused on; no bound was added.
  'crates/sweep/src/blend/battery.rs 20 M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery'
  # build.rs 5 -> 3 (ONEHOME, finished-body doors): `fillet_edges` and
  # `chamfer_edges` take the scalar's finished body (`F: FinishedBody`),
  # so their `T: Decide + Bounds` is now `F::Scalar: Bounds` in a
  # `where` clause, which names the same seam and no compound bound.
  'crates/sweep/src/blend/build.rs 3 M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery'
  # surgery.rs 14 -> 15: `support_boundary_clearance` is the ring
  # carry-through pass's support-boundary arm split into its own
  # function — the same edge-blend seam, reading brackets only where
  # `ring_clearance` and the piece meters already do, plus one
  # selection definite by a setback (which side of the trim the rim
  # lies on; DL5(b), as `CircleFrame::misses`), the precedent
  # `seam_split_param` set in this file.
  # 15 -> 17: `split_param_in_span` is `seam_split_param`'s read split
  # off with its window test returned as the answer (the same DL5(b)
  # representation pick, now read by a plan to word its own refusal),
  # and `strip_clearance` is the ring carry-through pass's planar-strip
  # arm, reading brackets only where `ring_clearance`, `piece_along` and
  # `boxed_reach` already do, as `support_boundary_clearance` does.
  # 17 -> 18: `arc_window` is the cut-off arc's window read that
  # `CapSliver::of` and `attach_contact` share, its one bracket read the
  # anchor pick: re-read at the half turn where the seam's read spans
  # half a turn. Both anchors answer a parameter of the same point, so
  # it is a representation pick (DL5(b), as `seam_split_param`'s branch
  # shift); its other bracket read refuses a non-finite read, and
  # whether the window runs forward stays each caller's.
  # 18 -> 22: `ArcReads::arc_past` reads a circle point's angle past `t`
  # through `geom::Azimuth::near`, a `Decide` door (the window's cut
  # side and the rename's half-period mark, both at the least band
  # outside the log, audit row F31), where it rotated by hand through
  # `atan2`. So its impl block and the three readers that reach it
  # (`strip_reading`, `piece_distance`, `piece_along`) name `Decide`
  # beside `Bounds`. No bracket read is added: the brackets read are
  # `past_misses`' as before, and the decided rename picks between
  # names of one angle.
  # Those four doors left `geom-core/tests/bounds_census.rs`' roster of
  # sole-`Bounds` doors when they gained `Decide`; their DL5(b)
  # dispositions move here, unchanged:
  # - `impl ArcReads for geom::Circle`: an arc's closed-form extremes
  #   (`arc_distance`, `arc_along`). `arc_misses` reads the stored window's and the angle's
  #   brackets, asking `geom::periodic_window_may_hold`, to SELECT, per
  #   extreme, between the arc's two ends and the whole circle's value;
  #   the result is a margin `ring_clearance` decides, and the branch is
  #   the value channel's (a dual's bracket is its value's). The branch
  #   is locally constant off the switch, and AT the switch the two
  #   candidates agree in value and first-order tangent (the end is the
  #   point realising the whole circle's extreme, where that extreme is
  #   stationary), so no seed's tangent depends on the branch. An
  #   uncertain bracket takes the whole circle's value, a sound bound
  #   wherever the truth lies. The on-axis `lo() <= 0` guards select the
  #   whole-circle pair, which bounds the arc's wherever `c` is and
  #   equals the ends' pair where a point scalar takes it.
  # - `piece_along`, `piece_distance`: an edge's extent along a
  #   direction, and its near and far distance from a point, over its own
  #   window. A segment reads no bracket (its clamped foot is `max`/`min`
  #   arithmetic); a circle's reads are `ArcReads`', whose
  #   disposition these inherit.
  # - `strip_reading`: a support ring's three-way reading against a
  #   plane–plane band's strip, as `CapSliver::read_cycle` reads an
  #   end-face cycle: `piece_along`'s extents and the witnesses'
  #   projections are read through `sure` to SELECT inside, crossing or
  #   neither. An inside ring joins the request's verdict, whose faces
  #   the reach must still read inside; a decided ring the screen stands
  #   down on is left to the ring pass, which meters it whole; any
  #   reading not certain is neither, metered as before. It inherits
  #   `ring_clearance`'s DL5(b) disposition and the reach's.
  # surgery.rs 22 -> 24: the mixed rim's carve and the support-boundary
  # meter's level, each needing `Bounds` only for callees argued above,
  # so `Decide` alone fails to compile at those calls:
  # - `rim_phase_mixed`, `rim_phase_annulus`'s walk with one band face
  #   per link, calls `seam_split_param`, `split_fragment` and
  #   `strut_foot`. It reads no bracket of its own.
  # - `impl StripLevel`, the level `support_boundary_clearance` reads
  #   each strip through, calls `piece_distance`, `piece_along` and
  #   `boxed_reach`, and inherits their dispositions. It makes two
  #   bracket reads, both SELECTIONS. `(rim_at - at_trim).lo() > 0.0`
  #   picks which side of the trim the rim lies on, definite by a setback
  #   (DL5(b)); an indefinite read refuses. An arc window's
  #   `(t1 - t0).lo() > 0` and `(sweep - π).hi() < 0` admit the wedge
  #   only when it is certainly one, since an uncertain read takes the
  #   whole circle, a sound bound. Its margins are `max`es of the
  #   pieces' extents, arithmetic, and `ring_clearance` decides them.
  # 24 -> 26: `level_clearance` and `cycles_clearance` are
  # `support_boundary_clearance`'s per-face read split out so the open
  # band's torus link reads its supports through it too (arm (e) of
  # `ring_clearance_pass`); they read brackets only through
  # `StripLevel::clearance` and `ring_clearance`, as that arm did.
  # 26 -> 27: `impl StripLevel` gained the clip of a line or circle
  # piece to a wedge (`within`, `arc_within`, `graze`, `missed`,
  # `settle`), under the impl's own bound. Their bracket reads are
  # SELECTIONS between sound windows: a line's crossing clips only where
  # its sign is certain, a circle that may lie wholly inside keeps its
  # window, and a part is dropped only when certainly short of an edge
  # by more than the band (`reach::sure`), anything nearer kept as a
  # superset. No decision is taken there: every reading, a touch's
  # included, is classified by `ring_clearance`. The new occurrence is
  # the unit row
  # `a_piece_beside_a_wedge_reads_clipped_and_a_deciding_touch_escalates`,
  # generic over the scalar `StripLevel::clearance` takes, reading
  # brackets only for the midpoint its assertions quote.
  'crates/sweep/src/blend/surgery.rs 27 M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery'
  # reach.rs 9 -> 14: `sign` decides a reference point's side of a
  # bound past its bracket (`±1` decided, `0` -- a vacuous bound --
  # where not), replacing the self-division `x/|x|` that gave the
  # poison interval at a zero; `side`, `half_space` and `sheet_fn` are
  # the bound constructors that call it (the last picks either sign of
  # a plane by decision, both enclosing); `screened` is the reach's
  # check of the support screen's premise, one bracket of a strip bound
  # against `escalate`, as `Least::read` reads a cell's. Each decides
  # only the meter's own question, and refuses loudly or not at all.
  # 14 -> 13: `sheet_clip` reads topo's face cover along the sheet
  # axis and takes no bracket of its own, so it is `Decide` alone.
  # 13 -> 14: `misses` reads a sheet rectangle's widths against
  # `escalate` (`sure`), the meter's own question as `Least::read`
  # reads a cell's, and grants nothing but "nothing here to meter".
  # 14 -> 15: `mixed_corner_reach` builds a mixed corner's bounds with
  # the same constructors (`half_space`, `canonical_axis`) and reads no
  # bracket of its own.
  'crates/sweep/src/blend/reach.rs 15 M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery'
  # planar.rs 3 -> 4, ruled.rs 3 -> 2, end_face.rs new at 5: the
  # cut-off both open bands end in left `ruled.rs` for its own file when
  # the plane–plane band took it too — the sliver meter's two
  # constructors and its rim reader, the rim split and the cut-off's
  # first step, each reading brackets only through the piece meters and
  # `seam_split_param`'s window test as before — and the planar band's
  # `cut_off_plan` calls the shared plan. The same seam, and the same
  # reads, moved and shared; no new decision reads a bracket.
  # `turn_plan` plans a chamfer overrun's far band through
  # `cut_off_plan`, for its sliver, and reads no bracket of its own.
  'crates/sweep/src/blend/open/planar.rs 5 M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery'
  'crates/sweep/src/blend/open/ruled.rs 2 M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery'
  # end_face.rs 5 -> 7: `foot_param` is the one read of where a foot
  # lands on its rim (`split_param_in_span`'s window test, worded as the
  # run-out), and `shared_rims_clear` meters two cut-offs' feet on one
  # rim, deciding only through `classify` over a span metered as the
  # split meters it; the two sliver constructors became one.
  # 7 -> 9: `CapSliver`'s impl block and `apart` reach
  # `ArcReads::arc_past` through `piece_along`, so they name `Decide`
  # beside `Bounds` for the same decided rename (surgery.rs' 18 -> 22);
  # they read no bracket of their own. Their dispositions, moved here
  # from `bounds_census`' sole-`Bounds` roster when they gained `Decide`:
  # - `impl CapSliver`: the end-face sliver meter `clearance` reads no
  #   bracket itself (its reads are `ArcReads::arc_misses`' and the
  #   on-axis guards', through `piece_distance` and `piece_along`), and
  #   its result is the margin `ring_clearance` decides, so it inherits
  #   that door's DL5(b) disposition and no other.
  # - `apart`: a lower bound on two end-plane pieces' distance, for the
  #   sliver's inside reading; it reads no bracket itself (its reads are
  #   `piece_distance`'s and `piece_along`'s), and its result is one term
  #   of `CapSliver::inside_point` or `ring_inside`, which only `sure`
  #   decides, so it inherits that door's disposition and no other.
  # 9 -> 10: `feet_in_order` is `shared_rims_clear`'s decision split
  # out so a junction's feet meter decides through it too.
  # 10 -> 9: `feet_in_order` decides through `classify_reported` and
  # carries its report on the refusal, so it takes `Decide` alone and
  # holds no bound; no bound was added.
  'crates/sweep/src/blend/open/end_face.rs 9 M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery'
  # junction.rs new at 2: the junction's moves left `surgery.rs`'s
  # mixed rim for their own file when the open band took them too.
  # `split_mate` reads brackets only through `seam_split_param`'s window
  # test, as the mixed rim's split did; `feet_clear` meters a straight
  # link's two feet along it, deciding only through `classify`, as
  # `shared_rims_clear` meters two cut-offs'. The same seam and the same
  # reads, moved and shared; no new decision reads a bracket.
  # 2 -> 4: `strut_foot` moved here from `surgery.rs` as a junction's
  # own move, and `split_at` is `split_mate`'s split shared with the
  # annulus and ladder walks; each reads brackets only through
  # `seam_split_param`'s window test or not at all, as before the move.
  # `surgery.rs` 26 holds: it lost `strut_foot` and gained `arc_pieces`,
  # which reads a sweep's bracket only to select how many pieces to cut
  # and whether each is certainly under a half turn, an uncertain read
  # taking the whole circle.
  'crates/sweep/src/blend/junction.rs 4 M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery'
  # M6-2, the SSI rung-3 certificate.
  # The fitted door's fourth body is `projected_hull_lane` (`Decide +
  # Bounds + CertifiedEnclosure`, the bound its three siblings carry):
  # a net's projected row's piece hulls and its canonical-composite span
  # bounds, every value crossing into certification arithmetic through
  # `Interval::from_certified`. It took the seat of
  # `sphere_circle_image_lane`, retired with the Hermite image, so the
  # count is unmoved. Same seam, reached only through
  # `FittedLane::certified`.
  # C2 as ratified on PR 5652 (limbs 1 and 2 owed by every carrier)
  # adds `limb2_offset_sup`, limb 2's one reader for every carrier
  # (a closed form through its enclosing net), at that limb's bound.
  # 14 -> 15: `RowAtRest`, the stored row's certification at rest as a
  # certify half. Its `run` restates the clause the trait declares
  # (`geom_core::CertifyHalf`, the 2026-12-03 entry) and reads no
  # bracket: it hands its arguments to `PcurveCache::recertify` with the
  # fitted door.
  'crates/geom-brep/src/pcurve_cache.rs 15 M6-2, the SSI rung-3 certificate; C2 2026-10-24 (PR 5652), limb 2 for every carrier kind at the same bound; the limb 2 per-operand net (Limb2Net) and the tangent touch read on the two operands shared partition (touch_enclosure) at that bound, 2026-11-29 under the C2 precedent (C7: the tangent witness reads limb 2), retroactive Ev review; 2026-12-03 (PR 8100), a certify half at the clause its trait declares (RowAtRest)'
  # The fitted lane's door value, beside the bodies it holds:
  # `FittedLane::certified`'s block (`Decide + CertifiedBounds`) is the
  # certification RIGHT the value stands for, so the type cannot be
  # written at a scalar without it, and no bracket is read here — the
  # door holds four `pcurve_cache` function pointers and hands its
  # arguments on. The second is `wiring_rows::
  # holds_the_certified_fitted_lane`, which forms that constructor at
  # each certifying scalar and so restates its bound and nothing wider,
  # in a `#[cfg(test)]` module that reads no bracket.
  'crates/geom-brep/src/fitted_lane.rs 2 M6-2, the SSI rung-3 certificate; the fitted door value `FittedLane::certified` and its wiring row at the same bound'
  'crates/geom-brep/src/ssi.rs 2 M6-2, the SSI rung-3 certificate'
  # 16 -> 14: the rung-3 witness helper `witness` (`Decide + Bounds +
  # CertifiedEnclosure`, two occurrences) went: it evaluated the carrier
  # at its domain middle and read no bracket, and its callers in
  # `ssi.rs` now take `Curve3::mid_point`, the witness pin's own point.
  # The seam is unmoved: the branch certificate keeps its bounds.
  # 20 -> 18: the accounting's reader of a tube's boxes, `tube_boxes`
  # (`Decide + Bounds + CertifiedEnclosure`, two occurrences), reads at
  # `f64` alone, as each of its callers does; the ℝ³ chain's builder
  # keeps its bound, now on `CoverBase`'s block. The seam is unmoved.
  'crates/geom-brep/src/ssi/certify.rs 18 M6-2, the SSI rung-3 certificate; its two-chart tube (probe_tube_pair, pair_tube_chain) at the same bound; its limbs 1-2 alone (incidence_limbs), which certify_branch now calls, at the same bound; limb 2s hold of the image to its chart knot rectangle (chart_domain_limb), read by limb 2 and by the fitted pcurve door, at the same bound'
  # M7-8, the declare-and-check edge lane.
  # 6 -> 8: the edge lane's door value (`NurbsLane`) gained a second
  # body, `analytic_rung3` (`Decide + Bounds + CertifiedEnclosure`, two
  # occurrences): the analytic rung-3 carrier's C2 limbs checked at the
  # edge certificate — its offset from each operand (limbs 1–2, through
  # `pcurve_cache::limb2_offset_sup`) and the uniqueness tube
  # (limb 3). It reads no bracket. It hands the carrier and the two
  # analytic operands to `ssi::certify::certify_branch` (M6-2's seam,
  # ratified at this bound) with `Limbs::Tube`, and its bound is its
  # callee's: nothing weaker compiles. The kernel reaches it only through `NurbsLane::certified`;
  # it is public so the at-rest rows can run the limb directly.
  # C2 as ratified on PR 5652 adds `analytic_edge_limbs`, the analytic
  # pair's limbs for a carrier of every kind, at `analytic_rung3`'s bound.
  # The within-band reader (`[ev]` PR 7898, 2026-11-30): C2 limb 2's
  # reader under its own name, its measured miss, and its rows' limb 2
  # alone, at the analytic limbs' bound. 6 -> 8: `stages`, the reader's
  # body run detached so that only its answer is logged, is `read`'s own
  # bound split off it (one seam, no new reader).
  'crates/geom-brep/src/within_band.rs 10 PR 7898 (2026-11-30), the within-band reader at limb 2s bound, bounded on certifying scalars with both bracket doors; necessity in geom-core real.rs; PR 8924 (2026-12-11) adds edge_operand, the edge certificates entry to the same reader at the face locus, whose two bounds are reads own'
  'crates/geom-brep/src/within_band/rows.rs 2 PR 7898 (2026-11-30), the within-band rows reading limb 2 alone at the readers bound'
  'crates/geom-brep/src/edge_nurbs.rs 24 M7-8, the declare-and-check edge lane; the rung-3 tube body at M6-2; its NURBS x NURBS twin (nurbs_pair_limbs) at the same bound; its incidence alone for OnPair (plane_nurbs_incidence) at the same bound; C2 2026-10-24 (PR 5652), the analytic limbs for every carrier kind at the same bound; the pcurve mint'"'"'s image of every carrier on a spline chart (general_chart_image) at chart_image'"'"'s bound, PR 6532 under the M7-8 / C2 precedent, retroactive Ev review; the lane'"'"'s curved-partner twin (curved_nurbs_limbs) and the body the two share (residual_nurbs_limbs) at plane_nurbs_limbs'"'"'s bound, 2026-11-12 under the M7-8 / C2 precedent, retroactive Ev review; the tangent witness limb 2 and touch (tangent_witness_limb, tangent_touch_limb) at the analytic limbs bound, 2026-11-29 under the C2 precedent (C7), retroactive Ev review; necessity in geom-core real.rs'
  # M7-8's 2026-09-02 amendment, the lane's split as a BOUND: the one
  # DOOR that names the certified body `plane_nurbs_limbs`, the lane's
  # door value `NurbsLane::certified`'s block (`Decide +
  # CertifiedBounds`) — the shape `FittedLane::certified` has: the
  # certification RIGHT the value stands for, so the type cannot be
  # written at a scalar without it; it holds one function pointer to
  # `plane_nurbs_limbs` and reads no bracket. The second is
  # `wiring_rows::holds_the_certified_nurbs_lane`, which forms that
  # constructor at each certifying scalar and so restates its bound and
  # nothing wider, in a `#[cfg(test)]` module that reads no bracket.
  # 2026-10-25 adds the edge door split (Ev's ruling on PR 5689, the
  # geom-brep README's C2): the certification doors' impl block and the
  # engine they share (`run_checks`), at the lane's bound, so a scalar
  # that may not certify cannot name them.
  # certify.rs 4 -> 6 (the lanes over `Certifies`): `SplineFoot`'s
  # constructor block, and `wiring_rows::holds_the_certified_spline_foot`,
  # which forms that constructor and so restates its bound. The type is
  # declared over `Certifies`, so the two that were a sole
  # `CertifiedBounds` name it; the block's one read is the seed's bracket
  # midpoint, as before, and neither decides anything.
  # certify.rs 6 -> 7: the storing door's admitting side at a `Sym`
  # (`StoresCrossing for Sym<T>`), which names the lane's bound to call
  # `NurbsLane::admit_stored`; that function reads the candidate's bracket
  # midpoint inside the lane's own block and adds no bound.
  'crates/geom-brep/src/certify.rs 7 M7-8 2026-09-02, the lane split as a BOUND; the lane door value `NurbsLane::certified` and its wiring row at the same bound; 2026-10-25, the edge door split as a BOUND, the certifying doors and their engine (which reads limb 2 for a net stated on an analytic chart, PR 6826); 2026-12-02, the storing door (GERM U4d, `[ev]` PR 8020) admits at a `Sym` through `NurbsLane::admit_stored`, at the same bound'
  # 2026-12-03 (Ev's ruling on `[ev]` PR 8100; `geom-core` README DL5.3):
  # a certify half's `run` is declared `where T: Certifies +
  # CertifiedBounds`, once on the trait and once on the symbolic tier's
  # forwarding of a half to the scalar under it. Neither reads a bracket;
  # the clause is what makes the half no function at a dual. An impl
  # that calls a certifying routine restates it to make the call, in its
  # own file at its own pin; the trait's clause, not the impl's, is what
  # stops the call at a dual.
  'crates/geom-core/src/certify_half.rs 2 2026-12-03 (PR 8100), the certify half: the clause on CertifyHalf::run and the symbolic tiers forwarding of a half at the same clause'
  # 2026-10-25, the edge door split as a BOUND (PR 5689): the certifying
  # scalars' edge door bodies their policies run, at the certifying
  # doors' own bound, and nothing else in the file.
  'crates/topo/src/policy_lane.rs 2 2026-10-25, the edge door split as a BOUND; the certifying door bodies'
  # M9-2 PR-1, the chart-region overlap predicate.
  'crates/topo/src/chart_region.rs 28 M9-2 PR-1, the chart-region overlap predicate; the region door value `RegionLane::certified` and its wiring row at the same bound'
  # 2026-08-29, the advisory-check registry. Its bound is the same
  # registry's door with the coincidence door split off to run at rest
  # (`run_checks_at_rest_on`): `run_checks_on` is that door with the job
  # run at once, so the two doors are one registry body at one bound.
  # The doors read `at_rest::LocalizeLane` (`Decide + AtRestPolicy` and
  # the overlap's localizing lane) since the at-rest census became a
  # resident (stage 5 C); the separation resident's bound retired with
  # it, so the four are the three doors and `connectedness`.
  'crates/editor-core/src/checks.rs 4 2026-08-29, the advisory-check registry; its at-rest door'
  # 2026-09-02, the certified at-rest validator and the shell verbs.
  # `validate.rs` carries the at-rest validator's bounds, 22 of them:
  # the 10 public doors of the module doc's door roster (5 at
  # `CertifiedBounds`, their 5 `_structural` twins at `Bounds`); the 2
  # `AtRestBody` methods beside the roster (`validate`, which is
  # `validate_geometric` keeping its verdict, and
  # `validate_pseudomanifold`, the tier-3′ door reading it), each at its
  # door's own `CertifiedBounds` bound; the 7 private passes they share
  # (`structural_via`,
  # `validate_geometric_certified`,
  # `tier3_local_checks`, `tier3_local_checks_marked`,
  # `contact_marks_via`, `pseudomanifold_certificate_via`, and
  # `census_verdict`, the census tail both tier-3′ paths end in, at the
  # census's own `Bounds`); `CertifiedLanes::held`, the one spelling of
  # the certified lanes those doors hold, at `CertifiedBounds`; one
  # test helper (`check1`); and `ring_pairs`, check 9's broad phase over
  # a face's rings, at `Decide + Bounds` under the driver amendment
  # (argued beside `topo::census` in `geom-core/src/real.rs`).
  # The tier-3′ ones among them reach `census::census_and_certify`, which
  # is why the census took the C10 tree as its pre-filter — the driver
  # amendment's seam, argued in the ledger under 2026-07-29 beside
  # `separation`.
  'crates/topo/src/validate.rs 23 2026-09-02, the certified at-rest validator; the three census doors and ring_pairs under 2026-07-29 (M5 PR 8), the driver amendment; geometric, the structural door (validate_geometric_structural, same bound, same battery) handing back the per-entity facts it decided, 2026-11-23 (PR 6893: a caller holding an unfinished body runs the local battery to get the value)'
  # The census's BVH pre-filter: `Trees::build`, `Candidates::build`,
  # the three census entries above them (`census_and_certify`,
  # `census_traces`, `census_with`) and the backstop's own tree over its
  # reach boxes (`sweep_cross_solid_backstop`) — spatial-index driver
  # code over the C10 tree, under the driver amendment like `separation`.
  # The seventh is `collinear_overlaps`, the edge-edge pass's candidates
  # over the same edge boxes, lifted out for ∖'s reading of coincident
  # edges. The eighth is `flush_at_rest`, its candidates the planar faces
  # whose boxes meet in a tree over the same `face_box` reads: the bound
  # reaches the box and nothing else, each candidate read exactly.
  'crates/topo/src/census.rs 8 2026-07-29 (M5 PR 8), the driver amendment'
  'crates/topo/src/face_boxes.rs 1 2026-07-29 (M5 PR 8), the driver amendment'
  # shell.rs 2 -> 1 (ONEHOME, finished-body doors): `shell` takes the
  # scalar's finished body (`F: FinishedBody`), so its compound bound is
  # spelled on `F::Scalar` in a `where` clause; the seam is unchanged.
  # 1 -> 2 (CLEAR's verdict door): `cavity_embedded`, which asks the
  # clearance engine's verdict door (`topo::clearance::embedded`) of the
  # moved clone and maps its answer to the shell's refusals. It reads no
  # bracket; the bound is the door's own, at the door that already
  # carries it (`shell_open_at`).
  # shell.rs 2 -> 4 (the lanes over `Certifies`): `shell` and
  # `shell_open` name `CertifiedPolicy` beside their `F::Scalar:
  # CertifiedBounds`, the bound of the door both call (`shell_open_at`),
  # for `props.rs`'s reason. Neither reads a bracket.
  'crates/topo/src/shell.rs 4 2026-09-02, the certified at-rest validator'
  # SEAT-4, in the `Bounds` trait's own doc rather than the
  # `bounds_allowlist` ledger: the verb dispatch site, which decides
  # nothing and reads no bracket. 2 -> 1: SEAT-9 was the shell
  # door's own second header, and the shell door is now a VALUE the
  # caller passes (`topo::ShellDoor`), so the seam SEAT-9 argued for
  # has nothing left in it. Each run door is a method of its own
  # payload type, and the five door headers name the bound through the
  # one `DoorScalar` alias (rostered below): the 2 are its declaration
  # and its blanket impl, one bound set spelled once.
  'crates/verbs/src/run.rs 2 SEAT-4, in the Bounds trait doc'
  # LIB-G2's LB3 (ruled 2026-08-08), homed in the file's own module docs.
  "crates/profile/src/path/arc_fillet.rs 3 LIB-G2's LB3 (ruled 2026-08-08), in the file's module docs"
)

# THE ANCHOR PLACE'S SITES, the one entry this gate pins by NAME rather
# than by spelling. `geom_brep::AnchorPlace` is the door through which
# the slide (`geom_brep::surface_anchored_at`) reads a place off a value
# (`real.rs`'s ledger, the 2026-12-06 `anchor_place` entry). Its one
# constructor is bounded on a SOLE `CertifiedBounds`, and the read runs
# through the door's private fields inside a `T: Real` function, so the
# compound matcher above sees neither. What the entry admits is one
# operation, so what is pinned is where the door is minted and where it
# is spent: every PRODUCTION line naming `AnchorPlace::new` or calling
# `surface_anchored_at`, counted per file. A second caller reds here,
# naming the entry; it is admitted only by a ledger entry arguing the
# same-set test for it, cited into this list. Test code is not scanned
# (`--skip-cfg-test`): a row may mint the door. WHAT THIS CANNOT SEE: a
# name re-exported under another (`use … as`), or the constructor reached
# as `<AnchorPlace<_>>::new`, which matches neither spelling.
ANCHOR_PLACE_SITES=(
  'crates/topo/src/props.rs 3 2026-12-06 (Ev on PR 7835), anchor_place: the two scalars that supply the door, and the face measure'"'"'s anchor'
)
ANCHOR_PLACE_RE='\bAnchorPlace::new\b|\bsurface_anchored_at[[:space:]]*[(]'

gate_anchor_place_sites() {
  local entry path n got hits bad=0
  local -A want=() seen=()
  for entry in "${ANCHOR_PLACE_SITES[@]}"; do
    path=${entry%% *}; n=${entry#* }; n=${n%% *}
    want["$path"]=$n
  done
  hits=$(gate_rust_code --skip-cfg-test "${GATE_PRODUCTION_FILES[@]}" | gate_grep -E "$ANCHOR_PLACE_RE")
  while IFS= read -r path; do
    [ -n "$path" ] || continue
    seen["$path"]=1
    got=$(printf '%s\n' "$hits" | gate_grep -c "^$path:")
    if [ "$got" != "${want[$path]:-0}" ]; then
      printf '%s\n' "$hits" | gate_grep "^$path:"
      printf 'ANCHOR PLACE: %s names the door %s times, its entry argues for %s\n' "$path" "$got" "${want[$path]:-0}"
      bad=1
    fi
  done < <(printf '%s\n' "$hits" | gate_grep -v '^$' | gate_record_file | sort -u)
  for path in "${!want[@]}"; do
    if [ -z "${seen[$path]:-}" ]; then
      printf 'ANCHOR PLACE: %s names the door 0 times, its entry argues for %s\n' "$path" "${want[$path]}"
      bad=1
    fi
  done
  if [ "$bad" = 1 ]; then
    gate_error "the anchor place's door is minted or spent where its ledger entry (real.rs, the 2026-12-06 \`anchor_place\` entry) does not argue it — a second use of a place read off a value needs its own entry, arguing that its result is the same set at every place"
    exit 1
  fi
}

# The paths alone, for the SCAN's exclusion filter, which reads them
# through `gate_record_anchor_any` — the same builder the per-entry count
# check reads one path through. See the select in `gate()` for why the
# two halves have to be one predicate.
gate_allowlist_paths() {
  local entry
  for entry in "${BOUNDS_ALLOWLIST[@]}"; do
    printf '%s\n' "${entry%% *}"
  done
}

# THE LIST IS READ BEFORE IT IS USED, and a malformed entry is refused
# rather than mis-parsed. Every field is load-bearing and every one of
# them fails QUIETLY when it is wrong: a non-numeric count makes `-eq`
# die mid-run, a missing label makes the label silently become the
# count, a duplicate path double-counts its file into the OK line, and
# a path with a space shifts every field one place right. So the shape
# is checked once, before any scan, and named.
#
# TAKES THE ENTRIES AS ARGUMENTS rather than reading the array, which
# is what makes it testable at all: the self-test harness runs the gate
# as a subprocess and cannot plant a list, so the malformed cases call
# this function directly with lists the array never holds.
gate_allowlist_wellformed() {
  local entry path rest pinned label bad=""
  local -A seen=()
  for entry in "$@"; do
    case "$entry" in
      *' '*) ;;
      *) bad+="  [$entry]: not \`PATH COUNT RULING\` -- no fields after the path"$'\n'
         continue ;;
    esac
    path=${entry%% *}; rest=${entry#* }; pinned=${rest%% *}; label=${rest#* }
    if [ "$label" = "$pinned" ] || [ -z "${label// /}" ]; then
      bad+="  [$entry]: no RULING after the count -- an entry with no ruling to name is not an entry yet"$'\n'
    fi
    case "$pinned" in
      ''|*[!0-9]*|0*)
        bad+="  [$entry]: the count is not a positive decimal integer"$'\n'
        continue ;;
    esac
    if [ -n "${seen["$path"]+set}" ]; then
      bad+="  [$entry]: $path already has an entry -- one file, one ratification"$'\n'
    fi
    seen["$path"]=1
  done
  if [ -n "$bad" ]; then
    printf 'MALFORMED ALLOWLIST ENTRY:\n'
    printf '%s' "$bad"
    gate_error "$(gate_name): the allowlist entry listed above under MALFORMED ALLOWLIST ENTRY is not a usable \`PATH COUNT RULING\` row, so this gate cannot say what it exempts or what it pins -- and every one of these shapes fails silently rather than loudly if it reaches the scan. Fix the entry; do not work around it downstream"
    exit 1
  fi
}

# THE PINS, CHECKED AGAINST THE TREE. The scan above answers "is this
# bound in a ratified file"; this answers "is it one of the bounds that
# file was ratified FOR", to the only resolution a per-file list has.
# It runs LAST, and after the census, because an edit that is both a
# new alias and a moved count is the census's to diagnose: a NAME's
# uses spread past the file it is declared in, and an extra bound does
# not.
#
# WHAT IS COUNTED IS OCCURRENCES, NOT RECORDS -- the
# `…Bounds`/`…Enclosure` doors standing in a compound group on a record,
# or ONE where the record is caught only as a trait declaration. A
# record is a STATEMENT, and a statement holds more than one bound;
# KNOWN GAP 6 carries the argument and what the reading is not. The
# reader does both readings, so the count is the matcher's own and
# cannot drift from it.
gate_allowlist_counts() {
  local records=$1 entry path rest pinned label recs have dir bad=""
  BOUNDS_OCCURRENCE_TOTAL=0
  for entry in "${BOUNDS_ALLOWLIST[@]}"; do
    path=${entry%% *}; rest=${entry#* }; pinned=${rest%% *}; label=${rest#* }
    recs=$(printf '%s\n' "$records" | gate_grep -E "$(gate_record_anchor "$path")")
    if [ -z "$recs" ]; then
      have=0
    else
      have=$(printf '%s\n' "$recs" | gate_bound_reader count |
        awk '{ s += $1 } END { print s + 0 }')
    fi
    BOUNDS_OCCURRENCE_TOTAL=$((BOUNDS_OCCURRENCE_TOTAL + have))
    if [ "$have" -eq "$pinned" ]; then continue; fi
    if [ "$have" -gt "$pinned" ]; then
      dir="MORE than the entry argues for"
    else
      dir="FEWER than the entry argues for"
    fi
    bad+="  $path: the entry pins $pinned, this tree carries $have -- $dir"
    [ -f "$path" ] || bad+="; the file is not in this tree"
    bad+=$'\n'"    ratified as: $label"$'\n'
  done
  if [ -n "$bad" ]; then
    printf 'RATIFIED FILE, COMPOUND-BOUND COUNT MOVED:\n'
    printf '%s' "$bad"
    gate_error "$(gate_name): the compound-bound occurrence count listed above under RATIFIED FILE, COMPOUND-BOUND COUNT MOVED is not the count its allowlist entry pins. An entry is per FILE and the ratification it names is per SEAM, so the count is what stands in for WHICH bounds the file was ratified for: a file that GAINED an occurrence is writing a bound nobody argued -- on a new line or beside an existing one -- and one that LOST one has an entry claiming a seam it no longer carries. Neither is repaired by editing the number. Re-argue the seam against geom-core/src/real.rs's Bounds scope rule and the ratification named beside each line above, and move the pin in the change that carries the argument"
    exit 1
  fi
}

# THE ALIAS ROSTER, AND IT IS NOT AN ALLOWLIST — BUT IT IS NOT INERT
# EITHER. Read the two apart before adding to either. A FILE FILTER above
# exempts a file from the SCAN; a roster entry changes no scan hit and
# exempts no file from anything the matcher does. What it DOES do is make
# the CENSUS below green for the name it lists, and that is an exemption
# surface for the check it ships with: the cheap way to green a new alias
# is a new roster line, which is exactly the edit
# `plant_new_alias_in_ratified_file` plants. So an entry earns its place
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
#   crates/*/src fires here, INCLUDING inside a file the list above
#   ratifies — where the scan is silent, and where the new name's uses
#   would otherwise spread `pub` through the tree with nothing anywhere
#   recording that they exist. That is ONE SLIVER of the ride-along
#   KNOWN GAP 6 describes: the DECLARATION and nothing else. What
#   catches the rest of a ratified file's ride-along is the COUNT its
#   entry pins, which speaks after this check for the reason given at
#   `gate_allowlist_counts`; what neither reads is a bound SWAPPED for
#   another at the same count.
#
#   THE MITIGATION IS PROVED RATHER THAN ASSUMED. GAP 3's only defence is
#   that the declaration is written in a spelling this matcher catches and
#   sits in a ratified file. Line breaks no longer take that defence away
#   — a record is a statement — so what does is a spelling with no
#   `trait <name>` token in it at all, the macro-pasted name of GAP 4.
#   Write `ArcCarrierScalar`'s declaration that way and the defence is
#   gone with the entry still in place, the uses still spreading and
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
# fixture below now plants the ratified declaration, which is what makes
# the check runnable, and the retirement case is planted as
# `plant_roster_file_gone`.
#
# `CertifiedBounds` IS DELIBERATELY NOT HERE. Its two definition lines are
# dropped by the anchored skip declared above, whose subject check
# already watches the same property for it — by exact text, in its own
# file. A second watcher would be a second thing to keep in step.
BOUNDS_ALIAS_ROSTER=(
  # LIB-G2's LB3 (ruled 2026-08-08), homed in the file's own module docs —
  # the same ratification the `arc_fillet.rs` entry above cites. The uses
  # are in profile/src/path/{family,program}.rs; they are S124 / D68, and
  # they are unchecked.
  'crates/profile/src/path/arc_fillet.rs ArcCarrierScalar'
  # 2026-07-29 (M5 PR 8), the driver amendment — the same ratification
  # the `eval/mod.rs` entry above cites, and the declaration's own doc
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
  # `run.rs` entry above cites. The name exists so the five run doors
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
# the scan wants; `names` emits `PATH NAME` for a DECLARATION, which is
# what the alias census wants; `count` emits the record's occurrence
# count, which is what each allowlist entry's pin is compared against.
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
      # KNOWN GAP 6 pins: `T: Decide + Bounds + CertifiedEnclosure` is
      # one parameter and TWO occurrences.
      cnt = 0
      for (k in brk)
        if (brk[k] > 0 && brk[k] + oth[k] >= 2) cnt += brk[k]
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

# The census. It runs AFTER the scan, and the order is the argument: a new
# alias in an UNRATIFIED file is an ordinary scan hit and `ratify before
# allowlisting` is the message that edit needs. This check exists for the
# edits the scan lets through — a declaration going quiet where it stands,
# and a name minted inside a file the list above already ratifies.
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
    msg="$(gate_name): the roster entry listed above under ROSTERED, FILE NOT IN THE TREE names a path this tree does not have. A roster entry is a register of a LIVE blind spot — a name whose uses this matcher cannot read — so an entry whose declaration is gone registers nothing and this gate cannot tell dead decoration from an alias that was retired without its entry. If the alias was RETIRED, delete the entry in that same change. If it MOVED, re-anchor the entry to the new path (the declaration at the new path is an ordinary scan hit and needs a file filter with its own ratification). Do not leave the entry standing"
  fi
  if [ -n "$missing" ]; then
    printf 'ROSTERED, NO DECLARATION FOUND:\n'
    printf '%s' "$missing" | sort
    msg="${msg:+$msg
}$(gate_name): this gate can no longer see the roster entry listed above under ROSTERED, NO DECLARATION FOUND — the file is still there and its declaration is not in a spelling this matcher catches. Minted through a macro, so there is no \`trait <name>\` token to read (KNOWN GAP 4), assembled across two statements (KNOWN GAP 1), or renamed. KNOWN GAP 3's ONLY defence is that the declaration fires and its file is ratified, so that defence is now gone while every use of the name goes on spreading. Spell the declaration back, or re-derive the roster and say in the entry what stands in its place; do NOT delete the entry to make this green"
  fi
  if [ -n "$extra" ]; then
    printf 'DECLARATION FOUND, NOT ROSTERED:\n'
    printf '%s' "$extra" | sort
    msg="${msg:+$msg
}$(gate_name): the trait declaration listed above under DECLARATION FOUND, NOT ROSTERED is not on this gate's alias roster. It hands a Bounds/Enclosure door to a NAME, and every USE of that name is a bound this matcher cannot read (KNOWN GAP 3) — including uses in files no entry above names. A file entry does not cover it: the entries exempt a file from the SCAN, and this is not a scan hit. Add a roster entry naming the ratification that licenses the name, or spell the bound out at the use sites where the matcher can see it"
  fi
  if [ -n "$msg" ]; then
    gate_error "$msg"
    exit 1
  fi
}

gate() {
  gate_allowlist_wellformed "${BOUNDS_ALLOWLIST[@]}"
  gate_require_crate_sources
  gate_exact_skip_subject
  local records hits
  local -a allowed=()
  # The shared CODE-ONLY view in its STATEMENT record shape, so comment
  # text and literal bodies never reach the matcher and a declaration
  # arrives with its whole `where` clause whatever the line breaks (see
  # the header). Read ONCE: the scan, the census and the per-entry count
  # are three questions about one record set.
  records=$(gate_rust_code --statements "${GATE_SOURCE_FILES[@]}" | gate_matcher)
  # THE EXEMPTION IS THE COUNT CHECK'S PREDICATE, NOT A SECOND READING OF
  # THE FILE COLUMN. `gate_allowlist_counts` attributes a record to an
  # entry with `gate_record_anchor "$path"`, and the scan drops exactly
  # what that anchor claims: `gate_record_anchor_any` over the same
  # paths, negated. GIVEN A NON-EMPTY LIST the two are one predicate —
  # a record is exempt from the scan if and only if it is attributed to
  # some entry's pin — so an exemption granted here is a count somewhere,
  # and the entry that grants it is the entry that carries it. Planted
  # as `plant_colon_path_beside_entry`.
  #
  # THE QUANTIFIER IS LOAD-BEARING. An EMPTY list is `gate_grep -vE ''`,
  # which drops every record and would green this gate over nothing;
  # `gate_record_anchor_any` refuses no homes for that reason, and the
  # refusal is `lib.sh`'s to make terminal — it prints from a command
  # substitution here, so the status this gate sees is the substitution's
  # and the diagnosis lands on a gate that then goes green. What holds
  # the quantifier today is that the list is a LITERAL array in this
  # file, not a check: `gate_allowlist_wellformed` reads the entries it
  # is given and has nothing to say about there being none.
  #
  # WHAT THE EQUIVALENCE STILL DOES NOT BUY is the entry NAMING the file
  # it exempted. A path carrying a `:LINE:` shape of its own —
  # `…/boxes.rs:12:x.rs` — satisfies the `boxes.rs` anchor, so it is
  # exempt from the scan AND counted into that entry's pin: the pin moves
  # and reds, naming `boxes.rs` rather than the file that gained the
  # bound. Registered at KNOWN GAP 8.
  mapfile -t allowed < <(gate_allowlist_paths)
  hits=$(printf '%s\n' "$records" | gate_grep -v '^$' |
    gate_grep -vE "$(gate_record_anchor_any "${allowed[@]}")" |
    gate_record_file | sort -u)
  if [ -n "$hits" ]; then
    echo "$hits"
    gate_error "compound Bounds/Enclosure bound outside the ratified seams above — see geom-core/src/real.rs (Bounds scope rule); ratify before allowlisting"
    exit 1
  fi
  gate_alias_roster_census "$records"
  gate_allowlist_counts "$records"
  gate_production_sources
  gate_anchor_place_sites
  gate_ok "no compound Bounds/Enclosure bound outside the ratified seams; the anchor place's door is minted and spent only where its entry argues; each of the ${#BOUNDS_ALLOWLIST[@]} ratified files carries the count its entry pins ($BOUNDS_OCCURRENCE_TOTAL occurrences in total -- bracket doors standing in a compound group, plus one for each record caught only as a trait declaration); and the ${#BOUNDS_ALIAS_ROSTER[@]} rostered alias names are each declared where their entry says, with no unrostered declaration beside them"
}

# THE CLEAN FIXTURE CARRIES EVERY LIST'S OWN SUBJECT, and it has to.
# The census reports a roster entry whose file is not in the tree, and
# the count check reports an allowlist entry whose file carries a
# different number of compound bounds than it pins — so a clean tree is
# one where every rostered declaration is present and spelled the way
# the matcher reads it, and every allowlisted file carries exactly the
# count its entry names. That is what "clean" means for this gate, both
# lists being part of what it checks; without it every fixture would
# red on the lists rather than on what it plants.
#
# THE FILES ARE SYNTHESISED FROM THE ENTRIES, never spelled a second
# time. A fixture that restated the counts would be a second place they
# live and would go stale against the first; derived, the clean tree is
# a satisfying tree BY CONSTRUCTION, and what proves the pin against
# the real seams is the gate's own pass over `crates/*/src`. A rostered
# declaration REPLACES one of its file's synthesised records rather
# than adding to it, because the declaration is itself a record.
gate_plant_clean() {
  local entry path name n i decl
  local -A rostered_decl=()
  gate_plant_clean_sources "$1"
  # The anchored skip's home is one more of this gate's own subjects,
  # for the reason `lib.sh` gives at `gate_exact_skip`.
  gate_exact_skip_plant_home "$1"
  for entry in ${BOUNDS_ALIAS_ROSTER[@]+"${BOUNDS_ALIAS_ROSTER[@]}"}; do
    path=${entry%% *}; name=${entry##* }
    rostered_decl["$path"]="pub trait $name: Decide + Bounds {}"
  done
  for entry in "${BOUNDS_ALLOWLIST[@]}"; do
    path=${entry%% *}; n=${entry#* }; n=${n%% *}
    mkdir -p "$1/${path%/*}"
    : > "$1/$path"
    decl=${rostered_decl["$path"]:-}
    if [ -n "$decl" ]; then
      printf '%s\n' "$decl" >> "$1/$path"
      unset 'rostered_decl[$path]'
      n=$((n - 1))
    fi
    for ((i = 1; i <= n; i++)); do
      printf 'pub fn seam_%d<T: Decide + Bounds>(_t: T) {}\n' "$i" >> "$1/$path"
    done
  done
  for path in ${!rostered_decl[@]+"${!rostered_decl[@]}"}; do
    mkdir -p "$1/${path%/*}"
    printf '%s\n' "${rostered_decl[$path]}" > "$1/$path"
  done
  for entry in "${ANCHOR_PLACE_SITES[@]}"; do
    path=${entry%% *}; n=${entry#* }; n=${n%% *}
    mkdir -p "$1/${path%/*}"
    for ((i = 1; i <= n; i++)); do
      printf 'pub fn anchor_site_%d() { let _ = surface_anchored_at(()); }\n' "$i" >> "$1/$path"
    done
  done
}

# A second caller of the slide, outside the file its entry argues for.
plant_a_second_anchor_caller() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn g() { let _ = geom_brep::surface_anchored_at(s, a, Some(geom_brep::AnchorPlace::new())); }\n' \
    > "$1/crates/planted/src/lib.rs"
}

# The door minted once more inside the file whose entry counts it.
plant_a_third_door_in_its_file() {
  printf 'pub fn h() { let _ = Some(geom_brep::AnchorPlace::new()); }\n' >> "$1/crates/topo/src/props.rs"
}

# The door named in prose, a trailing comment, a string and a test.
plant_anchor_place_prose_and_a_test() {
  mkdir -p "$1/crates/planted/src"
  {
    printf '/// Read through [`AnchorPlace::new`] by `surface_anchored_at(..)`.\n'
    printf 'pub fn ok() {} // surface_anchored_at(s, a, p)\n'
    printf 'pub const S: &str = "AnchorPlace::new()";\n'
    printf '#[cfg(test)]\nmod tests {\n    #[test]\n    fn mints() { let _ = surface_anchored_at(s, a, Some(AnchorPlace::new())); }\n}\n'
  } > "$1/crates/planted/src/lib.rs"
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
# `where Self: Real` + sole `T: Bounds` impl. The gate MUST fire on it,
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

# The property that stops this being S56/S59 a third time: the matcher is
# shaped by the NAME, so an alias that does not exist yet is already
# covered. This case goes red the day someone narrows `\w*Bounds` back to
# an enumeration of the names in the tree today.
plant_unknown_alias() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f<T: Decide + RingBounds>(_t: T) {}\n' > "$1/crates/planted/src/lib.rs"
}

# The `…Enclosure` rows (DUAL-DESIGN DL4): a compound naming the
# certified door, `CertifiedEnclosure`, outside the allowlist must fire,
# in both operand orders — planted one at a time for the same blindness
# reason as the `Bounds` pair — and the name-shaped matcher covers an
# `…Enclosure` alias that does not exist in the tree today, exactly as
# it covers `RingBounds`. The suffix is what reads the
# `CertifiedEnclosure` compounds the ratified entries below pin.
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
# and both geom nurbs files, and the cheap way green would be to allowlist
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

# THE ALIAS-ROSTER CASES. Each plants ONE edit that the SCAN lets through,
# because an edit the scan already reds says nothing about this check.
#
# The declaration going quiet WHERE IT STANDS: `arc_fillet.rs` is on the
# file list, so the scan is silent either way, and the spelling below is
# one this reader cannot read — the trait's NAME is pasted by a macro, so
# there is no `trait <name>` token for the declaration test to find
# (KNOWN GAP 4). Line breaks are no longer such a spelling: a record is a
# statement, so the multi-line `where` block rustfmt converges on arrives
# whole. Without this check the edit removes KNOWN GAP 3's whole defence
# with nothing red anywhere.
plant_alias_declaration_gone_silent() {
  mkdir -p "$1/crates/profile/src/path"
  {
    printf 'macro_rules! carrier {\n'
    printf '    ($n:ident) => {\n'
    printf '        pub trait $n: Decide + Bounds {}\n'
    printf '    };\n'
    printf '}\n'
    printf 'carrier!(ArcCarrierScalar);\n'
  } > "$1/crates/profile/src/path/arc_fillet.rs"
}

# THE SAME DECLARATION IN THE FORM `rustfmt --edition 2021` CONVERGES ON,
# and it is a must-NOT-fire case now: the census SEES it, so KNOWN GAP
# 3's defence is intact and nothing is owed. It reds the day a record
# stops being a statement.
plant_alias_declaration_rustfmt_block() {
  mkdir -p "$1/crates/profile/src/path"
  {
    printf 'pub trait ArcCarrierScalar: Decide\n'
    printf 'where\n'
    printf '    Self: Bounds,\n'
    printf '{\n'
    printf '}\n'
    printf 'pub fn seam_1<T: Decide + Bounds>(_t: T) {}\n'
    printf 'pub fn seam_2<T: Decide + Bounds>(_t: T) {}\n'
  } > "$1/crates/profile/src/path/arc_fillet.rs"
}

# The RENAME, which is the same file with a different name in it: the
# roster entry goes missing AND an unrostered declaration appears, so this
# is the case that shows the two halves compose into one diagnosis. It is
# asserted on the `extra` half, which the fixture above cannot produce.
plant_alias_renamed() {
  mkdir -p "$1/crates/profile/src/path"
  printf 'pub trait ArcCarrier: Decide + Bounds {}\n' \
    > "$1/crates/profile/src/path/arc_fillet.rs"
}

# A SECOND alias minted inside a file the list already ratifies —
# `topo/src/props.rs`, ratified under M5 PR 11 for the certified-
# quadrature plumbing. The scan is silent on it (the file is filtered) and
# the new name's uses would then spread with nothing recording that they
# exist. One sliver of KNOWN GAP 6's ride-along, and only that sliver: the
# pinned count moves too, and this is the diagnosis that wins, for the
# reason at `gate_allowlist_counts`.
plant_new_alias_in_ratified_file() {
  printf 'pub trait TubeCarrier: Decide + Bounds {}\n' >> "$1/crates/topo/src/props.rs"
}

# THE PRICE OF THE ROSTER, planted rather than left to be discovered: an
# alias carrying only BRACKET doors is outside this gate's class, and it
# is still asked for an entry, because what the roster registers is a name
# whose uses this matcher cannot read — not a verdict that the name is
# illegal. The entry is where somebody says which of the two it is.
plant_bracket_only_alias_in_ratified_file() {
  printf 'pub trait TubeBracket: CertifiedBounds {}\n' >> "$1/crates/topo/src/props.rs"
}

# THE ALIAS MOVED, and the SCAN is what reports it: the declaration at a
# path no entry names is an ordinary hit, and the scan runs before the
# census, so this case never reaches the roster check at all. That is the
# reason a moved entry needs no census message of its own. This case reds
# the day an entry above stops naming an exact path.
plant_alias_declaration_moved() {
  mkdir -p "$1/crates/profile/src/path"
  rm -f "$1/crates/profile/src/path/arc_fillet.rs"
  printf 'pub trait ArcCarrierScalar: Decide + Bounds {}\n' \
    > "$1/crates/profile/src/path/arc_fillet2.rs"
}

# THE ALIAS RETIRED — the case the header used to assert was safe because
# "its entry leaves in the change that retires it", with nothing checking
# that it did. The declaration's file is gone and the entry stands; the
# scan has nothing to say (there is no declaration anywhere) and the
# census is the only reader left. Before this the same tree, and a roster
# entry naming a path that never existed at all, both left the gate
# GREEN.
plant_roster_file_gone() {
  rm -f "$1/crates/profile/src/path/arc_fillet.rs"
}

# KNOWN GAP 3 ITSELF, MEASURED. The declaration in its ratified home, and
# the three shapes `family.rs` actually writes the name in — a free
# function, a public trait generic over it, and an impl block — in a file
# NO entry names. The gate must PASS: `T: ArcCarrierScalar` is character
# for character the sole bracket bound `plant_sole_bracket_bounds` pins as
# must-NOT-fire, which is why no WIDENING of the matcher separates them
# and why the answer to D68 is not a bigger regex. A matcher keyed on the
# ROSTER's names does separate them — read the header's GAP 3 for what it
# costs, which is the close S63 forbids. This case goes RED the day such
# a matcher is built, and GAP 3 has to be rewritten in the same change.
plant_alias_uses_invisible() {
  mkdir -p "$1/crates/planted/src"
  {
    printf 'pub fn open_arc<T: ArcCarrierScalar>(_t: T) {}\n'
    printf 'pub trait ArrivalSpec<T: ArcCarrierScalar> {}\n'
    printf 'impl<T: ArcCarrierScalar> ArrivalSpec<T> for Center<T> {}\n'
  } > "$1/crates/planted/src/lib.rs"
}

# THE CENSUS'S OWN NEAR MISS, and it is D102's named construct: a trait
# generic over a SOLE bracket bound. In a RATIFIED file the scan is silent
# and the census is the only reader left, so this is where its balanced
# `<…>` skip is observable — delete that skip and this case reds, asking
# for a roster entry for a name that aliases nothing.
plant_trait_generic_sole_bracket_ratified() {
  printf 'pub trait ArrivalSpec<T: CertifiedBounds> {}\n' >> "$1/crates/topo/src/props.rs"
}

# A COMPOUND BOUND IN A FILE WHOSE PATH CARRIES A COLON, beside a
# ratified entry whose path is a PREFIX of it. `boxes.rs:x.rs` is a
# different file from `boxes.rs` — a `:` is legal in a path here and in
# git — and no entry names it, so its bound is an ordinary scan hit. The
# entry's own file is left at its pinned count by the clean fixture, so
# the count check is silent and what fires here is the SCAN alone: the
# exemption is decided on the record, by the anchor the pin is attributed
# through, so a file that is not the entry cannot be dropped as one.
#
# THE CASE IS ASSERTED ON THE PATH AND NOT ON THE SCAN'S SENTENCE, which
# every other must-FIRE case here already pins. Firing at all is the
# harness' own assertion -- a planted violation that PASSES fails the
# case -- so what the WANT adds is the other half of the same column
# reading: the diagnosis NAMES the colon-carrying file whole, rather than
# naming the ratified entry it merely begins with.
plant_colon_path_beside_entry() {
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
  printf 'pub fn c<T: Bounds>(_t: T) {}\n' \
    > "$1/crates/topo/src/boolean/a:Bounds.rs"
}

plant_colon_path_compound_bound() {
  printf 'pub fn c<T: Decide + Bounds>(_t: T) {}\n' \
    > "$1/crates/topo/src/boolean/a:Bounds.rs"
}

# THE PIN'S TWO DIRECTIONS, one fixture each, on a file the list
# ratifies and the clean fixture writes at its pinned count. The GAIN is
# what the pin exists for: a second compound bound riding a ratification
# argued for the first, which a path filter cannot separate from it. The
# LOSS reds for its own reason, not for symmetry — an entry outliving
# the seam it names goes on exempting a file nobody has argued for
# since, which is the cover the next bound written there would ride.
plant_ratified_file_gains_a_bound() {
  printf 'pub fn second_seam<T: Decide + Bounds>(_t: T) {}\n' \
    >> "$1/crates/topo/src/props.rs"
}

plant_ratified_file_loses_a_bound() {
  local f=$1/crates/topo/src/props.rs
  awk 'NR > 1' "$f" > "$f.trimmed"
  mv "$f.trimmed" "$f"
}

# A SECOND BOUND ON AN EXISTING RECORD'S LINE, which is the shape a
# pin on RECORDS takes for free: one line, one record, two bounds. It is
# the ride-along arriving inside a line instead of on a new one, and it
# is why the reading is occurrences (KNOWN GAP 6).
plant_second_bound_on_one_record() {
  local f=$1/crates/topo/src/props.rs
  printf 'pub fn seam_1<T: Decide + Bounds, U: Decide + CertifiedBounds>(_t: T, _u: U) {}\n' \
    > "$f.two"
  awk 'NR > 1' "$f" >> "$f.two"
  mv "$f.two" "$f"
}

# The same loss taken to the end: the ratified file is gone and its
# entry still stands, which the diagnosis has to say out loud or a
# reader repairs it by editing the number.
plant_ratified_file_gone() {
  rm -f "$1/crates/topo/src/props.rs"
}

# THE PIN IS A COUNT AND NOT A TEXT PIN, planted rather than left to be
# assumed: one ratified compound bound replaced by an unrelated one at
# the same count PASSES here. That is KNOWN GAP 6's residue measured —
# the substitution a per-file count cannot see — and this case reds the
# day an entry becomes per-symbol, which is the day that gap is
# rewritten.
plant_ratified_file_swaps_a_bound() {
  local f=$1/crates/topo/src/props.rs
  awk 'NR > 1' "$f" > "$f.swapped"
  printf 'pub fn swapped_seam<T: Decide + geom_core::CertifiedBounds>(_t: T) {}\n' \
    >> "$f.swapped"
  mv "$f.swapped" "$f"
}

# THE MALFORMED-LIST CASES, run IN-PROCESS, and the exception is the
# harness's shape rather than a relaxation: every other case here is a
# real subprocess over a planted TREE, and the list is not in the tree —
# `--root` cannot reach it. So the check takes its entries as arguments
# and these cases call it with lists the array never holds, which is the
# same function `gate()` runs first.
gate_selftest_malformed() {
  local want=$1; shift
  local out
  if out=$( (gate_allowlist_wellformed "$@") 2>&1 ); then
    printf 'SELFTEST FAILED: the allowlist well-formedness check PASSED a malformed list (%s)\n' "$*" >&2
    exit 1
  fi
  case "$out" in
    *"$want"*) ;;
    *) printf 'SELFTEST FAILED (%s): the check fired with an unexpected message:\n%s\n' "$*" "$out" >&2
       exit 1 ;;
  esac
}

gate_selftest() {
  local want="compound Bounds/Enclosure bound outside the ratified seams"
  # The LIST's own shape, before any fixture: a check that runs before
  # every scan is worth nothing unless a malformed list is shown to
  # reach it. A path carrying a SPACE lands on the count field, which is
  # what the diagnosis names.
  gate_selftest_malformed "no fields after the path" 'crates/planted/src/lib.rs'
  gate_selftest_malformed "no RULING after the count" 'crates/planted/src/lib.rs 3'
  gate_selftest_malformed "not a positive decimal integer" 'crates/planted/src/lib.rs nine A ruling'
  gate_selftest_malformed "not a positive decimal integer" 'crates/planted/src/lib.rs 09 A ruling'
  gate_selftest_malformed "not a positive decimal integer" 'crates/pl anted/src/lib.rs 3 A ruling'
  gate_selftest_malformed "already has an entry" \
    'crates/planted/src/lib.rs 3 A ruling' 'crates/planted/src/lib.rs 4 Another ruling'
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
  gate_selftest_case "$want" plant_lifetime_beside_compound
  gate_selftest_case "$want" plant_relaxed_beside_compound
  gate_selftest_case "$want" plant_real_rs_signature
  gate_exact_skip_selftest "$want"
  gate_selftest_case "no longer in crates/geom-core/src/real.rs verbatim" plant_real_rs_alias_redefined
  gate_selftest_case "$want" plant_dual_equivalent_spelling
  gate_selftest_case "can no longer see the roster entry" plant_alias_declaration_gone_silent
  gate_selftest_case "is not on this gate's alias roster" plant_alias_renamed
  gate_selftest_case "is not on this gate's alias roster" plant_new_alias_in_ratified_file
  gate_selftest_case "is not on this gate's alias roster" plant_bracket_only_alias_in_ratified_file
  gate_selftest_case "$want" plant_alias_declaration_moved
  gate_selftest_case "FILE NOT IN THE TREE" plant_roster_file_gone
  gate_selftest_case "crates/topo/src/boxes.rs:x.rs" plant_colon_path_beside_entry
  gate_selftest_case "crates/topo/src/boolean/a:Bounds.rs" plant_colon_path_compound_bound
  gate_selftest_case "MORE than the entry argues for" plant_ratified_file_gains_a_bound
  gate_selftest_case "FEWER than the entry argues for" plant_ratified_file_loses_a_bound
  gate_selftest_case "MORE than the entry argues for" plant_second_bound_on_one_record
  gate_selftest_case "the file is not in this tree" plant_ratified_file_gone
  gate_selftest_case "ANCHOR PLACE: crates/planted/src/lib.rs" plant_a_second_anchor_caller
  gate_selftest_case "ANCHOR PLACE: crates/topo/src/props.rs names the door 4 times" plant_a_third_door_in_its_file
  gate_selftest_passes "the anchor place named in prose, a trailing comment, a string literal and a test module" \
    plant_anchor_place_prose_and_a_test
  gate_selftest_passes "a sole bracket bound in its fn, path-qualified, struct and trait-generic forms" \
    plant_sole_bracket_bounds
  gate_selftest_passes "Certifies with no bracket door beside it: sole, beside a decision bound, in a where clause, on a struct and as a supertrait" \
    plant_certifies_without_a_bracket_door
  gate_selftest_passes "a sole bracket bound in a where clause, two parameters bounded one each, and a wrapper type bounded beside its own parameter" \
    plant_where_clause_near_misses
  gate_selftest_passes "a bracket bound beside a lifetime, which is not a bound term" \
    plant_lifetime_bound_sole
  gate_selftest_passes "a bracket bound beside a relaxed ?Sized bound, which is not a bound term either" \
    plant_relaxed_bound_sole
  gate_selftest_passes "a rostered declaration in the multi-line where block rustfmt converges on, which the census reads" \
    plant_alias_declaration_rustfmt_block
  gate_selftest_passes "the spelling in a trailing comment, a block comment and a string literal" \
    plant_spelling_in_comments_and_literals
  gate_selftest_passes "an alias DECLARATION in its ratified home plus its uses in a file that is not ratified (KNOWN GAP 3, measured)" \
    plant_alias_uses_invisible
  gate_selftest_passes "a trait generic over a sole bracket bound inside a RATIFIED file, where the scan is silent and the census is the only reader left" \
    plant_trait_generic_sole_bracket_ratified
  gate_selftest_passes "one ratified compound bound replaced by another at the same count" \
    plant_ratified_file_swaps_a_bound
  gate_selftest_passes "a SOLE bracket bound in a file whose path carries a colon and ends in a bracket door's name, where a text half cut at the first colon hands the path itself to the walk" \
    plant_colon_path_sole_bound
  printf '%s selftest OK: passes a clean fixture, `Certifies` wherever no bracket door stands beside it (and fires where one does), and a sole bracket bound as a fn, a path-qualified fn, a struct, and a trait generic over one -- bare, nested two deep, and beside an `Fn(..) -> ..` parameter in both orders; fires on both operand orders of Decide+Bounds, of Decide+CertifiedBounds and of Decide+CertifiedEnclosure, on the same obligation spelled with no plus at all -- repeated on one parameter in a where clause, split between the generic list and the where clause, and broken across lines -- on a wrapper type that decides and reads brackets in its own where clause, on that same obligation written beside a lifetime and beside a relaxed ?Sized bound, neither of which is a bound term, on a path-qualified alias after the plus, on Bounds- and Enclosure-shaped alias names not in the tree today, on all three one-line spellings of a non-Bounds-named alias DECLARATION (pair, sole supertrait, where-clause) and on the multi-line `where` block rustfmt converges on from the third, which no line-based reader sees, on a compound bound in real.rs beside the skipped definition lines, on real.rs redefining the alias to carry Decide (through gate_exact_skip_subject), and on the equivalent spelling of dual.rs Bounds impl (GAP 2), on a compound bound in a file whose PATH carries a colon beside a ratified entry (boxes.rs:x.rs), which is a different file from the entry whose path it begins with, and on one in a colon-carrying path that ends in a bracket door name (a:Bounds.rs), named whole in both diagnoses; fires, through the ALIAS ROSTER, on a rostered declaration going quiet where it stands (its name pasted by a macro, which is what GAP 4 keeps), on the same declaration renamed (both halves of one diagnosis), and on a new alias -- compound OR bracket-only -- minted inside a file the list already ratifies, where the scan is silent, and on a roster entry whose file is no longer in the tree, which is the retirement the roster claims to make loud; fires, through the PINNED OCCURRENCE COUNT each allowlist entry carries, on a ratified file that has gained a compound bound, which is the silent inheritance S159 names, on one that has gained a SECOND bound inside a signature that already held one, which is that inheritance arriving where a record count cannot see it, on one that has LOST an occurrence, and on one that is gone entirely with its entry still standing; refuses, before any scan runs, an allowlist entry with no fields after its path, one with no ruling after its count, one whose count is not a positive decimal integer -- spelled out, zero-padded, or shifted off the end by a path carrying a space -- and a second entry for a path that already has one; passes the spelling written into a trailing comment, a block comment and a string literal, which the leading-`//` strip this gate carried fired on, a bracket bound beside a lifetime and one beside a ?Sized, which are SOLE bounds because neither is a bound term, a trait generic over a sole bracket bound inside a ratified file, a sole bracket bound in a where clause, two parameters bounded one each, a wrapper type bounded beside its own parameter (the near miss the grouping owes, and a shape the tree writes), a rostered declaration reformatted into the rustfmt where block, which the census still reads, one ratified compound bound swapped for another at the SAME occurrence count, which is what a per-file count cannot see (KNOWN GAP 6), a SOLE bracket bound in a colon-carrying path that ends in a bracket door name, where the file column ending at the first `:LINE:` is what keeps the path out of the text the walk reads, and KNOWN GAP 3 itself -- the alias declaration in its ratified home beside its uses in a file that is not, which this gate cannot see and does not claim to; fires, through the ANCHOR PLACE'"'"'S SITES, on a second file minting or spending the door and on its own file naming it once more, and passes the door named in prose, a trailing comment, a string literal and a test module; and it stays RED, with a diagnosis, when `grep` itself cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
