#!/usr/bin/env bash
# from-computed-sites.sh — `Real::from_computed` has no caller outside
# the admitting door(s) and a scalar's impl, but the sites a work item
# owns, each site carrying its class and reason where it is written; and
# `Real::from_place` has none outside a scalar's impl and the place steps
# the gate names. ONE home; ci.yml's `lint` job runs every gate here.
#
# THE SUBJECT (`crates/geom-core/README.md`, DL5.2). A computed `f64`
# re-entering `T` is sorted by what it is: a bound decides at `f64`,
# a place is handed to an evaluator as an `f64`, data is built at `T`,
# a constant enters by where it comes from, and a solved value the body
# stores enters through a door that runs its check at `T`
# (`geom_core::solved`). So `from_computed` is called by the door, by a
# scalar's own impl, and by an evaluator's private step for a value found
# by iteration and only read at; every other call is a re-entry some open
# work item still owes, marked at the site until it lands. No dual comes out
# of a call, which the type holds and this gate does not: the method
# answers at `Real::Value`. What is left to the gate is every other
# scalar, where a caller could take the number for data. A place enters
# through a method of its own, `from_place` (at `Sym` a node that reads
# as its point over the box that chose it), so it is no class of
# `from_computed`: the place step a place-taking evaluator keeps
# private is the only caller of `from_place` but a scalar's own impl,
# and the gate holds it there by name (FROM_PLACE_STEPS).
#
# THE SCAN is the production code (`lib.sh`'s reader, `#[cfg(test)]`
# dropped) of every crate under `crates/*/src` and every demo under
# `demos/*/src` (ordinary consumers of the public API), read in the
# statement view so a call rustfmt wraps over lines is one record. Every
# `from_computed` as a word is a site: a call `T::from_computed(x)`,
# a qualified `<Interval as Real>::from_computed(x)` and a point-free
# `.map(T::from_computed)` alike, except a definition
# (`fn from_computed`). No argument is exempt by its shape: a constant
# enters through `from_f64`, never here.
#
# THE MARKER. Every site carries its reviewed class where it is
# written, as an ordinary comment line
#
#   // from_computed: CLASS — REASON
#
# on the site's line or above it in the same statement. The walk up
# from a site passes comment-only lines and the lines of its own
# statement and stops where another statement ends (a line ending in
# `;`, `{` or `}`, a match arm's `,`, a blank line, a `fn`, an
# attribute), so a marker covers the statement it heads and never a
# later one; the nearest marker the walk meets is the site's, so one
# marker covers every site of its statement below it, and two sites of
# one statement with different classes each carry their own. The walk
# is `site_markers.py`'s. There is no table: a new site carries its
# marker, and a site that goes takes its marker with it. The `fn` a
# site stands in is the last `fn` the file declares before it.
#
# THE CLASSES (the marker's CLASS). Three are no debt, and each is held
# to where it may stand, so a label cannot admit a site; a place the
# code chose is no class here, since it has `from_place`:
#
#   door          the solved-value door, which runs the check at `T`
#                 inside it: only in `geom-core`'s `solved` module
#                 (FROM_COMPUTED_DOOR_RE);
#   scalar        a `Real` impl's own `from_computed`, forwarding to its
#                 value scalar's: only inside a `fn from_computed`;
#   found         a number found by iteration (a foot, an iterate of a
#                 search), read at and never held, entered as its own
#                 unknown at the private step of an evaluator: only at a
#                 crate-private function FROM_COMPUTED_FOUND_STEPS names,
#                 each of which marks a site;
#   owed(R)       a re-entry the work item R owns: a stored value not yet
#                 behind a door, a bound, a place held at `T`, data to
#                 build at `T`, a fitted value. Each marker goes when its
#                 site does.
#
# R owns its sites while its file has a `status:` line that is not
# `closed`: `open`, `dispatched`, and `parked` or `deferred` too (the
# debt is scheduled, not gone). An item with no status line owns nothing.
#
# THE NET ENTRY'S CENSUS. The door `geom_core::solved::admit_net` is
# generic: it builds a fitted net at `T` with a lift only it constructs
# (`NetLift`) and hands back the net beside what the caller's check
# returned, which must be a certificate's result (`NetCertificate`, whose
# implementors implement `net_certificate_roster::Listed`). The roster
# module is no seal: the certificates live in the crates that certify
# nets, so any crate can implement `Listed`, and the types alone close
# neither roster. This census does, by NAME rather than by call shape:
# outside `geom-core`'s `solved` module, every production mention of the
# word `admit_net` is a call (`admit_net(` or `admit_net::<…>(`) in a
# function NET_ENTRY_CALLERS names by path, and every mention of the
# word `net_certificate_roster` is an `impl …net_certificate_roster::Listed
# for <Type>` with the type NET_CERTIFICATES names by path. Any other
# mention reds: a `use` of either name (a rename with `as`, a re-export,
# an import of `Listed` by itself), a function pointer, an alias module.
# So an aliased door (`use …::admit_net as door`) and an aliased roster
# (`use …::net_certificate_roster as seal`) red at the `use`. A new caller
# or certificate reds until it is added, in the change that writes it,
# where review reads it.
#
# WHAT THE NET CENSUS CANNOT SEE:
#   - An item of a listed name in a nested module of a listed file:
#     `mod zz { fn admit_fit(…) { admit_net(…) } }` or
#     `mod zz { struct RowAdmitted; impl …Listed for RowAdmitted {} }`
#     inside `pcurve_cache.rs` reads as the listed caller or certificate.
#     The rosters key on `file:fn` and `file:Type`; the view knows the
#     last `fn` a file declared and the type an impl names, not the module
#     path either stands in, so a token scan cannot tell the two apart.
#   - A name built by a macro (`paste!`, `concat_idents!`): the view reads
#     source, not expansions.
#   - A glob that brings a name in unspelled: after
#     `use geom_core::solved::*;`, a function pointer `let d = admit_net;`
#     spells the word and reds, but a `Listed` reached through a glob of
#     the roster's parent and named only as `Listed` is read only where
#     the glob names the module (`use …::net_certificate_roster::*` reds
#     at the glob).
#   - A fit's net lifted WITHOUT the entry, by a spelling no census reads:
#     `NurbsCurve2::map_scalar` with `geom_core::lift::Embed` (or any
#     closure over `Lift::of`) enters each number through the one marked
#     `from_f64` in `geom-core`'s `lift.rs`, and names no `from_` token at
#     the caller. Whether a receiver is a fit's `f64` net is a type
#     question a token scan cannot answer, and production holds 278
#     `map_scalar` calls, almost all of them crossing stated or stored
#     data, so the gate does not forbid the spelling. PR 9209's sweep
#     gave each production hit lifting an `f64` value a disposition and
#     found none lifting a fit; a new one is review's to catch.
#
# THE ROOT DOOR'S CENSUS. `geom::StoresFoot::found` stands a number found
# on the value channel at the build's scalar, with the tangent of a step
# that its caller writes. A step that hands back what it was given claims
# that the number stands still, and no type can tell. So every production
# mention of `::found` is in a function FOUND_CALLERS names, where review
# has read which equation the number solves. No other associated function
# is called `found`, so the word after a path is the trait's. A definition
# (`fn found`) is no mention.
#
# WHAT REDS, each with its own tag:
#
#   ROOT      a mention of `::found` outside the functions FOUND_CALLERS
#             names, or a listed function that calls it nowhere;
#   ENTRY     outside `solved`, a mention of `admit_net` that is not a
#             call in a function NET_ENTRY_CALLERS names, a mention of
#             `net_certificate_roster` that is not an impl for a type
#             NET_CERTIFICATES names, or an entry of either list that
#             names nothing;
#   UNMARKED  a site no marker covers;
#   PLACE     a `from_place` site outside a scalar's own `fn from_place`
#             (the method of an impl of `Real`: a free function, a trait
#             default or any other `fn from_place` is no exemption) and
#             outside the crate-private functions FROM_PLACE_STEPS names
#             (bare `pub`, `pub const`, `pub unsafe`, `pub async` and
#             `pub extern` are public; the rule is crate-private, since
#             `Cell::split_at` and `Patch::split` are `pub(crate)`); a
#             site in an item after a listed step (a `static`, a macro);
#             a listed name declared twice in its file; a listed step
#             returning a closure or a function; or a listed step that
#             calls it nowhere;
#   STALE     a marker no site's walk meets (its site moved behind a
#             door: the marker goes in the same change);
#   CLASS     a marker whose class is not one of the above, whose reason
#             is empty, that does not parse as `CLASS — REASON`, or
#             whose owed class names a work item that does not own it
#             (missing, no status line, or closed);
#   WHERE     a class that is no debt, marked where it may not stand.
#
# KNOWN GAPS. What a token scan cannot see:
#   - Where a `fn` ends: the view holds no braces, so a site belongs to
#     the last `fn` declared until another item starts (`static`,
#     `const`, `struct`, `enum`, `impl`, `trait`, `mod`, `type`, `use`,
#     `macro_rules!`, an attribute). An item a `fn` body holds ends it
#     early, so its later sites read as unlisted (the loud side); a
#     nested `fn` or closure inside a listed step is the step's.
#   - A closure handed back through a type alias (`-> Stepper`, with
#     `type Stepper = Box<dyn Fn(f64) -> T>`), and a point-free
#     `T::from_place` stored inside a listed step: the step's own
#     signature and body are what review reads.
#   - `geom_core::sym`'s own `Sym::place`, `pub(super)` to the module
#     that builds the node: the type confines it, and nothing scans it.
#   - Which list a new step joins: FROM_PLACE_STEPS (a number the code
#     chose) or FROM_COMPUTED_FOUND_STEPS (a value found by iteration,
#     only evaluated at). That is a judgement about where every caller's
#     number comes from, so review checks it; no tool here does.
#   - An alias: `let lift = T::from_computed;` is one `<fn>` site and
#     the calls through `lift` are not read.
#   - A marker covers its statement: a new site written into a statement
#     that already carries one, below it, is covered by it unread.
#   - A helper that passes an `f64` through: a function taking an `f64`
#     and returning `T` by way of a marked site (`measured_foot`)
#     adds no site when a new caller hands it a value.
#   - What the door cannot hold, all of it the caller's: a residual that
#     does not depend on the value the door hands it, a band of the
#     caller's choosing (`Band::new(1e6, 1e7)` admits anything), and a
#     `T` built some other way and carried back through `W`.
#   - A lane concrete at one scalar: a solver written at `f64` whose
#     answer reaches a generic caller as `T = f64` (`replace_face`'s
#     `corner_of_root` and `offset_derive::SplineRoot`) never spells
#     `from_computed`, so a stored value it returns is not seen here.
#   - A re-entry spelled at a concrete scalar: `Sym::opaque(x)`
#     (`editor-core/src/analysis.rs`'s `AxisScalar::axis`) and
#     `Interval::from_bounds(x, x)` (`patch_carrier.rs`,
#     `pcurve_cache.rs`, `clearance.rs`). At a concrete `Interval` the
#     point embed is `from_f64`'s subject; neither is scanned.
#   - A `paste!`-built name and a macro body as expanded.
#   - `from_f64` spelling a computed value (`from-f64-allowlist.sh`'s
#     subject), test code, and every root outside `crates/*/src` and
#     `demos/*/src`: `tools/`, `benches/`, `examples/`, `build.rs`, an
#     `include!` of a file outside `src`, a crate nested below another's
#     `src`, and top-level crates such as `interval-transcendentals/`.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
FROM_COMPUTED_MARKERS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/site_markers.py"

FROM_COMPUTED_RULES=(ENTRY ROOT UNMARKED PLACE STALE CLASS WHERE)

from_computed_rule_message() {
  case "$1" in
    ENTRY) printf '%s' "the net entry's census (geom_core::solved::admit_net): a call of the entry, or an implementor of its certificate seal, that the gate's NET_ENTRY_CALLERS or NET_CERTIFICATES does not name, or a named entry that matches nothing. A fitted net enters T only where review has read its check: add the caller or the certificate type there, by path, in the change that writes it" ;;
    ROOT) printf '%s' "the root door's census (geom::StoresFoot::found): a caller that the gate's FOUND_CALLERS does not name, or a named one that calls it nowhere. The door gives a number found on the value channel the tangent of the caller's step, so the caller owes the equation that the number solves: the step is that equation's Newton step from the number held fixed, or, for a number read off a root, that reading at the root's own tangent. A step that hands back its argument claims that the number stands still. Say the equation at the call, and add the function there, by path, in the change that writes it" ;;
    UNMARKED) printf '%s' "a from_computed site outside the admitting door(s) and a scalar's impl, and not marked. A stored solved value enters through geom_core::solved::decide_admit; a place goes to a place-taking evaluator as an f64, whose private step enters it through from_place; a bound decides at f64 (crates/geom-core/README.md, DL5.2). A re-entry an open work item owns is marked '// from_computed: owed(<work item>) — <reason>', on its line or above it in the same statement" ;;
    PLACE) printf '%s' "a from_place site outside a scalar's own fn from_place and the crate-private place steps FROM_PLACE_STEPS names, or a listed step that calls it nowhere. Only a number the code chose to evaluate at is a place (crates/geom-core/README.md, DL5.2): at Sym it reads as its point over the box, so a value standing for a moving quantity entered there would read as a constant. A new place-taking evaluator's private step is added to the list, by path, in the change that writes it" ;;
    STALE) printf '%s' "a '// from_computed:' marker covers no site (the walk up from every site stops before it, or its site is gone): remove it in the change that removed its site, or move it into the statement it is about" ;;
    CLASS) printf '%s' "a '// from_computed:' marker has an unknown class, an empty reason, does not parse as 'CLASS — REASON', or is owed to no work item under work/ that owns it (a status line, not closed)" ;;
    WHERE) printf '%s' "a '// from_computed:' marker's class may not stand at its site: a door only in geom-core's solved module, a scalar impl only in its own fn from_computed" ;;
  esac
}

# The sites, one per line over the statement view on stdin:
# `file<TAB>line<TAB>word<TAB>ordinal<TAB>argument<TAB>fn<TAB>visibility
# <TAB>text`, the first four and the last saying where it stands for
# `site_markers.py` (the line its record starts at, the word matched and
# which match of it in the record).
from_computed_sites() {
  gate_record_awk -v WORD="${1:-from_computed}" '
    BEGIN { WRE = "(^|[^A-Za-z0-9_])" WORD "([^A-Za-z0-9_]|$)" }
    {
      if (!gate_record_split($0)) next
      t = GR_TEXT
      # The `fn` a site stands in: the last one the file declared before
      # it, until another item starts (a `static`, `const`, `struct`,
      # `enum`, `impl`, `trait`, `mod`, `type`, `use`, `macro_rules!` or an
      # attribute: a site after one stands in no `fn`, and one a `fn` body
      # holds reads as unlisted, the loud side), and whether that
      # declaration is public API
      # (bare `pub`, also `pub const`, `pub unsafe`, `pub async`,
      # `pub extern`) or crate-private (`pub(crate)`, `pub(super)` or
      # none). A `fn` named for the embed of a scalar (`from_computed`,
      # `from_place`) is that embed only as the method of an impl of
      # `Real` (`fn NAME(x: f64) -> Self`, or `-> Self::Value` where the
      # embed leaves the tangent off, which no free function can be); any
      # other is read as `NAME!free`. The view holds no braces, so where
      # an impl ends is not read.
      if (GR_FILE != file) { file = GR_FILE; fn = "-"; vis = "-"; under = 0 }
      if (t ~ /^[ \t]*(#!?\[|macro_rules!|(pub([ \t]*[(][^)]*[)])?[ \t]+)?(static|const|struct|enum|impl|trait|mod|type|use|unsafe[ \t]+impl)([ \t<]|$))/ && t !~ /(^|[^A-Za-z0-9_])fn[ \t]/) { fn = "-"; vis = "-" }
      if (t ~ /(^|[^A-Za-z0-9_])impl([ \t]|<)/) under = (t ~ /Real[ \t]+for[ \t]/)
      if (t ~ /^[ \t]*(macro_rules!|(pub([ \t]*[(][^)]*[)])?[ \t]+)?(unsafe[ \t]+)?(trait|struct|enum|mod|union)[ \t])/) under = 0
      if (match(t, /(^|[^A-Za-z0-9_])fn[ \t]+[A-Za-z_][A-Za-z0-9_]*/)) {
        decl = substr(t, RSTART, RLENGTH); head = substr(t, 1, RSTART)
        sub(/^.*fn[ \t]+/, "", decl); fn = decl
        if ((fn == "from_computed" || fn == "from_place") && !(under && t ~ /^[ \t]*fn[ \t]+[a-z_]+[ \t]*[(][a-z_]+:[ \t]*f64[)][ \t]*->[ \t]*Self(::Value)?[ \t]*$/)) fn = fn "!free"
        vis = (head ~ /(^|[^A-Za-z0-9_])pub([ \t]+(const|async|unsafe|extern([ \t]*"[^"]*")?))*[ \t]*$/) ? "pub" : "private"
      }
      at = GR_FILE "\t" GR_LINE
      o = 0
      while (match(t, WRE)) {
        o++
        pre = substr(t, 1, RSTART)
        s = RSTART + (substr(t, RSTART, 1) ~ /[A-Za-z0-9_]/ ? 0 : 1) + length(WORD)
        rest = substr(t, s)
        t = rest
        if (pre ~ /fn[ \t]+$/) continue
        sub(/^[ \t]+/, "", rest)
        if (substr(rest, 1, 1) != "(") { print at "\t" WORD "\t" o "\t<fn>\t" fn "\t" vis "\t" GR_TEXT; continue }
        d = 0; a = ""
        for (i = 1; i <= length(rest); i++) {
          c = substr(rest, i, 1)
          if (c == "(") { d++; if (d == 1) continue }
          else if (c == ")") { d--; if (d == 0) break }
          a = a c
        }
        # rustfmt leaves a trailing comma on a call it wraps.
        gsub(/[ \t]+/, " ", a); sub(/^ /, "", a); sub(/ ?,? ?$/, "", a)
        # The record ended inside the call: the view cut it at a `{`.
        if (d != 0 || a == "") a = "<block> " a
        print at "\t" WORD "\t" o "\t" a "\t" fn "\t" vis "\t" GR_TEXT
      }
    }'
}

FROM_COMPUTED_CLASS_RE='^(door|scalar|found|owed[(][A-Za-z0-9_.-]+[)])$'
# Where a class that is no debt may stand.
FROM_COMPUTED_DOOR_RE='^crates/geom-core/src/solved([.]rs$|/)'
# The place steps, `path:fn`: the only callers of `from_place` but a
# scalar's own impl, each crate-private.
FROM_PLACE_STEPS=(
  crates/geom/src/places.rs:at_sample
  crates/geom/src/curves/on_carrier.rs:at_a_point
  crates/geom-brep/src/certify.rs:row_cut
  crates/geom-brep/src/curve_face/line_patch.rs:cut_width
  crates/geom-brep/src/curve_face/line_quadric.rs:beside
  crates/geom-brep/src/curve_face/line_quadric.rs:placed
  crates/geom-brep/src/curve_pair/beside.rs:held_still
  crates/geom-brep/src/curve_pair/parted.rs:placed
  crates/geom-brep/src/curve_pair/plane.rs:stood
  crates/geom-brep/src/curve_face/line_patch.rs:own_across
  crates/geom-brep/src/curve_face/line_patch.rs:turn_together
  crates/geom-brep/src/curve_face/torus_place.rs:placed
  crates/geom-brep/src/extent.rs:anchor_step
  crates/geom-brep/src/pair_section.rs:run_window
  crates/geom-brep/src/pair_section/ruling.rs:cell_end
  crates/geom-brep/src/pcurve_cache/spline_incidence.rs:read_about
  crates/geom-brep/src/pcurve_cache/spline_incidence.rs:split_at
  crates/geom-brep/src/shares.rs:param_at
  crates/geom-brep/src/wall_touch.rs:place
  crates/sweep/src/blend/reach.rs:box_corner
  crates/topo/src/chart_region.rs:witness_place
  crates/topo/src/cover.rs:whole
  crates/topo/src/cover/cut_net.rs:cut_at
  crates/topo/src/draft/added.rs:place
  crates/topo/src/pcurves_rings.rs:window_half
  crates/topo/src/solid_contain/curved_edges/approach.rs:chosen
  crates/topo/src/spline_region.rs:grid_place
  crates/topo/src/spline_trim.rs:split
)
# The steps that enter a number found by iteration, read at and never
# held, as its own unknown: the only places a `found` marker may stand,
# each crate-private.
FROM_COMPUTED_FOUND_STEPS=(
  crates/geom/src/places.rs:at_place
  crates/geom-brep/src/curve_pair/polish.rs:recentred
  crates/geom-brep/src/dihedral_side.rs:at_place
  crates/topo/src/spline_trim.rs:refined
  crates/topo/src/spline_trim/side.rs:at_a_searched_point
  crates/topo/src/ring_path/spline_wall.rs:at_place
)

# The net entry's callers, `path:fn`, and its certificates, `path:Type`.
NET_ENTRY_CALLERS=(
  crates/geom-brep/src/edge_nurbs.rs:limbs_on
  crates/geom-brep/src/edge_nurbs.rs:plane_nurbs_incidence
  crates/geom-brep/src/edge_nurbs.rs:pair_limbs
  crates/geom-brep/src/pcurve_cache.rs:admit_fit
  crates/geom-brep/src/pcurve_cache.rs:admit_line
)
NET_CERTIFICATES=(
  crates/geom-brep/src/edge_nurbs.rs:PlaneNurbsIncidence
  crates/geom-brep/src/ssi/certify.rs:SsiCertificate
  crates/geom-brep/src/pcurve_cache.rs:RowAdmitted
  crates/geom-core/src/test_support.rs:TestCertificate
)

# The callers of the root door `StoresFoot::found`, `path:fn`.
FOUND_CALLERS=(
  crates/geom-brep/src/curve_face/store.rs:stored_beside
  crates/geom-brep/src/curve_pair/tangent.rs:meeting
  crates/geom-brep/src/curve_pair/tangent.rs:beside_a_point
  crates/geom-brep/src/curve_pair/tangent.rs:placed
  crates/geom-brep/src/curve_pair/tangent.rs:at_an_angle
  crates/geom-brep/src/pair_section.rs:polished
  crates/topo/src/link.rs:least_along
)

# The self-test's fixture tree holds none of the files above: it reads
# its own roster, one caller and one certificate it plants, one place
# step and one caller of the root door.
if [ "${FROM_COMPUTED_NET_FIXTURE:-}" = 1 ]; then
  NET_ENTRY_CALLERS=(crates/geom/src/net.rs:admitted)
  NET_CERTIFICATES=(crates/geom/src/net.rs:Limbs)
  FROM_PLACE_STEPS=(crates/geom/src/places.rs:at_place)
  FROM_COMPUTED_FOUND_STEPS=(crates/geom/src/found.rs:at_foot)
  FOUND_CALLERS=(crates/geom/src/root.rs:rooted)
fi

# The net entry's census over the statement view on stdin, outside the
# entry's home: one `CALL<TAB>file:fn` per call of `admit_net`, one
# `SEAL<TAB>file:Type` per `impl …net_certificate_roster::Listed for
# Type`, and one `NAME<TAB>file:line: text` per other mention of either
# word. The words are what the gate finds the files to read by, too.
NET_ENTRY_WORDS='admit_net|net_certificate_roster'
NET_ENTRY_HOME_RE='^crates/geom-core/src/solved([.]rs$|/)'
net_entry_sites() {
  gate_record_awk -v HOME_RE="$NET_ENTRY_HOME_RE" -v WORDS="$NET_ENTRY_WORDS" '
    BEGIN { WRE = "(^|[^A-Za-z0-9_])(" WORDS ")([^A-Za-z0-9_]|$)" }
    {
      if (!gate_record_split($0)) next
      t = GR_TEXT
      if (GR_FILE != file) { file = GR_FILE; fn = "-" }
      if (match(t, /(^|[^A-Za-z0-9_])fn[ \t]+[A-Za-z_][A-Za-z0-9_]*/)) {
        decl = substr(t, RSTART, RLENGTH); sub(/^.*fn[ \t]+/, "", decl); fn = decl
      }
      if (GR_FILE ~ HOME_RE) next
      # Each mention of either word, read one at a time: a call or an
      # impl is placed; anything else is a NAME.
      rest = t
      while (match(rest, WRE)) {
        word = substr(rest, RSTART, RLENGTH)
        after = substr(rest, RSTART + RLENGTH - 1)
        if (word ~ /[^A-Za-z0-9_]$/) { } else { after = "" }
        rest = substr(rest, RSTART + RLENGTH)
        if (word ~ /admit_net/) {
          if (after ~ /^[ \t]*(::<[^(]*>)?[ \t]*\(/ && t !~ /(^|[^A-Za-z0-9_])use[ \t]/) {
            print "CALL\t" GR_FILE ":" fn
            continue
          }
        } else if (t ~ /(^|[^A-Za-z0-9_])impl([ \t<]|$)/ && match(after, /^::Listed[ \t]+for[ \t]+[A-Za-z_][A-Za-z0-9_]*/)) {
          ty = substr(after, RSTART, RLENGTH); sub(/^.*for[ \t]+/, "", ty)
          print "SEAL\t" GR_FILE ":" ty
          continue
        }
        print "NAME\t" GR_FILE ":" GR_LINE ": " t
      }
    }'
}

# ENTRY verdicts: each site against its list, and each list entry
# against the sites.
net_entry_verdicts() {
  local sites=$1 kind list entry k
  local -a found
  mapfile -t found <<< "$sites"
  while IFS=$'\t' read -r k entry; do
    [ "$k" = NAME ] && printf 'ENTRY NAME %s: a mention of the net entry or its roster that is neither a listed call nor a listed impl\n' "$entry"
  done <<< "$sites"
  for kind in CALL SEAL; do
    if [ "$kind" = CALL ]; then list=("${NET_ENTRY_CALLERS[@]}"); else list=("${NET_CERTIFICATES[@]}"); fi
    while IFS=$'\t' read -r k entry; do
      [ "$k" = "$kind" ] || continue
      local listed=false e
      for e in "${list[@]}"; do [ "$e" = "$entry" ] && listed=true; done
      [ "$listed" = true ] || printf 'ENTRY %s %s is on no list\n' "$kind" "$entry"
    done <<< "$sites"
    for entry in "${list[@]}"; do
      gate_contains "$kind"$'\t'"$entry" "${found[@]}" ||
        printf 'ENTRY %s %s is listed and matches nothing\n' "$kind" "$entry"
    done
  done
}

# The root door's census over the statement view on stdin: one
# `file:fn<TAB>line<TAB>text` per mention of `found` after a path.
root_door_sites() {
  gate_record_awk '
    {
      if (!gate_record_split($0)) next
      t = GR_TEXT
      if (GR_FILE != file) { file = GR_FILE; fn = "-" }
      if (match(t, /(^|[^A-Za-z0-9_])fn[ \t]+[A-Za-z_][A-Za-z0-9_]*/)) {
        decl = substr(t, RSTART, RLENGTH); sub(/^.*fn[ \t]+/, "", decl); fn = decl
      }
      if (t ~ /::[ \t]*found([^A-Za-z0-9_]|$)/) print GR_FILE ":" fn "\t" GR_LINE "\t" t
    }'
}

# ROOT verdicts: each site against FOUND_CALLERS, and each entry against
# the sites.
root_door_verdicts() {
  local sites=$1 entry line text
  local -a seen=()
  while IFS=$'\t' read -r entry line text; do
    [ -n "$entry" ] || continue
    seen+=("$entry")
    gate_contains "$entry" "${FOUND_CALLERS[@]}" ||
      printf 'ROOT %s (line %s) is on no list: %s\n' "$entry" "$line" "$text"
  done <<< "$sites"
  for entry in "${FOUND_CALLERS[@]}"; do
    gate_contains "$entry" ${seen[@]+"${seen[@]}"} ||
      printf 'ROOT %s is listed and calls it nowhere\n' "$entry"
  done
}

# Every `fn` the view declares: `DECL<TAB>file:name<TAB>text`.
fn_decls() {
  gate_record_awk '
    {
      if (!gate_record_split($0)) next
      t = GR_TEXT
      if (match(t, /(^|[^A-Za-z0-9_])fn[ \t]+[A-Za-z_][A-Za-z0-9_]*/)) {
        d = substr(t, RSTART, RLENGTH); sub(/^.*fn[ \t]+/, "", d)
        print "DECL\t" GR_FILE ":" d "\t" t
      }
    }'
}

# PLACE verdicts over the `from_place` sites and the `fn` declarations on
# stdin: a site stands in a scalar's own `fn from_place` (the method of
# an impl of `Real`) or in a crate-private function FROM_PLACE_STEPS
# names; a listed step is declared once in its file, returns no closure
# (a step hands back what it evaluates, never a way to make places), and
# calls `from_place` somewhere.
from_place_verdicts() {
  awk -F'\t' -v STEPS="${FROM_PLACE_STEPS[*]}" '
    BEGIN { n = split(STEPS, st, " "); for (i = 1; i <= n; i++) step[st[i]] = 1 }
    $1 == "DECL" {
      if ($2 in step) {
        decls[$2]++
        if ($3 ~ /->.*(impl[ \t]+(Fn|FnMut|FnOnce)|dyn[ \t]+(Fn|FnMut|FnOnce)|fn[ \t]*[(])/) print "PLACE step " $2 " returns a closure or a function: " $3
      }
      next
    }
    NF >= 8 {
      file = $1; line = $2; arg = $5; fn = $6; vis = $7
      site = file ":" line ": from_place(" arg ") in " fn
      if (fn == "from_place") next
      if (!((file ":" fn) in step)) { print "PLACE " site " (no place step FROM_PLACE_STEPS names)"; next }
      seen[file ":" fn] = 1
      if (vis == "pub") print "PLACE " site ": " fn " is public: a place step is private to its crate"
    }
    END {
      for (i = 1; i <= n; i++) {
        if (!(st[i] in seen)) print "PLACE step " st[i] " is listed and calls from_place nowhere"
        if (decls[st[i]] > 1) print "PLACE step " st[i] " is declared " decls[st[i]] " times in its file: a listed name is one function"
      }
      printf "PLACES %d\n", n
    }'
}

gate() {
  gate_require_crate_sources
  gate_production_sources
  local files=("${GATE_PRODUCTION_FILES[@]}") f
  if [ -d demos ]; then
    while IFS= read -r f; do files+=("$f"); done < <(find demos/*/src -type f -name '*.rs' 2>/dev/null | sort)
  fi
  # The views go through files, and hold only the files that spell a word
  # the walks below read. (`fn_decls` reads declarations of the listed
  # place steps, each of which spells `from_place` or reds.)
  local -a spelled=()
  mapfile -t spelled < <(gate_files_spelling "from_computed|from_place|found|$NET_ENTRY_WORDS" "${files[@]}")
  local view=$GATE_VIEW_FILE.view lines=$GATE_VIEW_FILE.lines
  if ! (gate_rust_code --skip-cfg-test --statements ${spelled[@]+"${spelled[@]}"}) > "$view" ||
    ! (gate_rust_code --skip-cfg-test ${spelled[@]+"${spelled[@]}"}) > "$lines"; then
    gate_error "$(gate_name): the shared Rust reader could not build the statement view, so what it did not match is unknown — that is not a pass"
    exit 1
  fi
  local sites status=0
  sites=$(from_computed_sites < "$view") || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the site walk over the statement view" "$status" \
    "What it did not read is unknown."
  local marked
  status=0
  marked=$(python3 "$FROM_COMPUTED_MARKERS" from_computed \
    <(printf '%s\n' "$sites") \
    "$lines" \
    <(printf '%s\n' "${files[@]}")) || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker walk (site_markers.py)" "$status" "What it did not read is unknown."
  if [ "${FROM_COMPUTED_DUMP:-}" = 1 ]; then printf '%s\n' "$marked"; exit 0; fi
  local places
  status=0
  places=$({ from_computed_sites from_place < "$view"; fn_decls < "$view"; } | from_place_verdicts) || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the place step census" "$status" "What it did not read is unknown."
  local net
  status=0
  net=$(net_entry_sites < "$view") || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the net entry's census" "$status" "What it did not read is unknown."
  local roots
  status=0
  roots=$(root_door_sites < "$view") || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the root door's census" "$status" "What it did not read is unknown."
  local verdicts
  status=0
  verdicts=$(printf '%s\n' "$marked" | awk -F'\t' \
    -v CLASS_RE="$FROM_COMPUTED_CLASS_RE" \
    -v DOOR_RE="$FROM_COMPUTED_DOOR_RE" \
    -v FOUND="${FROM_COMPUTED_FOUND_STEPS[*]}" \
    '
    BEGIN { n = split(FOUND, fs, " "); for (i = 1; i <= n; i++) found[fs[i]] = 1 }
    /^STALE / { print; next }
    /^MALFORMED / { print "CLASS " substr($0, 11) " (not // from_computed: CLASS — REASON)"; next }
    NF >= 7 {
      file = $1; arg = $2; fn = $3; vis = $4; cls = $6; why = $7
      site = $5 ": from_computed(" arg ") in " fn
      if (cls == "-") { print "UNMARKED " site; next }
      if (cls !~ CLASS_RE) { print "CLASS " site ": class " cls; next }
      if (why ~ /^[ \t]*$/) print "CLASS " site ": " cls " with no reason"
      # A class that is no debt says where it may stand, and the gate
      # holds it there: the door in the solved-value module, a scalar
      # impl in a `fn from_computed`.
      if (cls == "door" && file !~ DOOR_RE) print "WHERE " site " (a door stands only in " DOOR_RE ")"
      if (cls == "scalar" && fn != "from_computed") print "WHERE " site " (a scalar impl stands only in its own fn from_computed)"
      if (cls == "found" && !((file ":" fn) in found)) print "WHERE " site " (no found step the gate names: FROM_COMPUTED_FOUND_STEPS)"
      if (cls == "found" && vis == "pub") print "WHERE " site ": " fn " is public: a found step is private to its crate"
      if (cls == "found") seen_found[file ":" fn] = 1
      if (match(cls, /\(.*\)/)) {
        print "OWED " substr(cls, RSTART + 1, RLENGTH - 2) "\t" site
        owed_n++
      }
      listed_n++
    }
    END {
      for (i = 1; i <= n; i++) if (!(fs[i] in seen_found)) print "WHERE found step " fs[i] " is listed and marks no found site"
      printf "COUNT %d %d\n", listed_n + 0, owed_n + 0
    }') || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker check" "$status" "What it did not compare is unknown."
  # An owed class names a work item that still owns the site: an item
  # file under `work/` with a `status:` line that is not `closed`.
  # `parked` and `deferred` still own it (the debt is scheduled, not
  # gone); an item with no status says nothing, and owns nothing.
  verdicts=$(printf '%s\n%s\n%s\n%s' "$verdicts" "$(net_entry_verdicts "$net")" "$(root_door_verdicts "$roots")" "$places")
  local owed row entry item
  owed=$(printf '%s\n' "$verdicts" | sed -n 's/^OWED //p' | sort -u)
  while IFS=$'\t' read -r row entry; do
    [ -n "$row" ] || continue
    item=$(find work -name "$row.md" -type f 2>/dev/null | head -1)
    if [ -z "$item" ]; then
      verdicts=$(printf '%s\nCLASS %s (no work item %s)' "$verdicts" "$entry" "$row")
    elif ! grep -q '^status:' "$item"; then
      verdicts=$(printf '%s\nCLASS %s (work item %s has no status line)' "$verdicts" "$entry" "$row")
    elif grep -q '^status: closed' "$item"; then
      verdicts=$(printf '%s\nCLASS %s (work item %s is closed)' "$verdicts" "$entry" "$row")
    fi
  done <<< "$owed"
  local rule line hit any=false
  for rule in "${FROM_COMPUTED_RULES[@]}"; do
    hit=false
    while IFS= read -r line; do
      case "$line" in
        "$rule "*) printf 'FROM-COMPUTED %s: %s\n' "$rule" "${line#"$rule "}"; hit=true ;;
      esac
    done <<< "$verdicts"
    if [ "$hit" = true ]; then
      any=true
      gate_error "$(gate_name) $rule: $(from_computed_rule_message "$rule")"
    fi
  done
  [ "$any" = false ] || exit 1
  local listed owed_n
  read -r listed owed_n < <(printf '%s\n' "$verdicts" | sed -n 's/^COUNT //p')
  GATE_SCAN_FILES=${#files[@]}
  gate_ok "every from_computed in crates/*/src and demos/*/src production code carries its marker ($listed): the admitting door(s), a scalar's impl, and $owed_n re-entries still owed to open work items; every from_place is a scalar's impl or one of the ${#FROM_PLACE_STEPS[@]} place steps; the net entry's ${#NET_ENTRY_CALLERS[@]} callers and ${#NET_CERTIFICATES[@]} certificates are its roster's; the root door's ${#FOUND_CALLERS[@]} callers are listed"
}

# --- SELF-TEST ---------------------------------------------------------
fixture_file=crates/geom/src/lib.rs
door_file=crates/geom-core/src/solved.rs
step_file=crates/geom/src/places.rs
found_file=crates/geom/src/found.rs
net_file=crates/geom/src/net.rs
root_file=crates/geom/src/root.rs

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/crates/geom/src" "$1/crates/geom-core/src" "$1/work/geom"
  printf 'pub fn decide_admit<T: Certifies>(c: f64) -> T {\n    // from_computed: door — the door\n    T::from_computed(c)\n}\n' > "$1/$door_file"
  printf 'fn at_place<T: Real>(x: f64) -> T {\n    T::from_place(x)\n}\n' > "$1/$step_file"
  printf 'fn at_foot<T: Real>(x: f64) -> T {\n    // from_computed: found — a foot, read at\n    T::from_computed(x)\n}\n' > "$1/$found_file"
  {
    printf 'pub fn f<T: Real>(foot: P) -> T {\n    // A note about the foot.\n    // from_computed: owed(owed-row) — a foot, owed\n    T::from_computed(\n        foot.x,\n    )\n}\n'
    printf 'impl Real for X {\n    fn from_computed(x: f64) -> Self::Value {\n        // from_computed: scalar — the impl forwards\n        X(Y::from_computed(x))\n    }\n    fn from_place(x: f64) -> Self {\n        X(Y::from_place(x))\n    }\n}\n'
    printf 'pub fn g() {\n    // from_computed: owed(owed-row) — a point-free lift, owed\n    let _ = v.map(T::from_computed);\n}\n'
    printf 'pub fn pair<T: Real>(a: f64, b: f64) -> (T, T) {\n    (\n        // from_computed: owed(owed-row) — the first\n        T::from_computed(a),\n        // from_computed: owed(other-row) — the second, owed elsewhere\n        T::from_computed(b),\n    )\n}\n'
    printf '#[cfg(test)]\nmod tests {\n    fn t() { let _ = T::from_computed(x.lo()); }\n}\n'
  } > "$1/$fixture_file"
  printf -- '---\nid: owed-row\nstatus: open\n---\n' > "$1/work/geom/owed-row.md"
  printf -- '---\nid: other-row\nstatus: open\n---\n' > "$1/work/geom/other-row.md"
  printf 'pub struct Limbs;\nimpl net_certificate_roster::Listed for Limbs {}\npub fn admitted<T: Certifies>(c: &N) -> Limbs {\n    let (_, b) = admit_net(c, enter, |n| check(n))?.into_parts();\n    b\n}\n' > "$1/$net_file"
  printf 'fn rooted<T: StoresFoot>(t: T::Value, q: P) -> [T; 1] {\n    T::found([t], |[t]| [step(t, q)])\n}\n' > "$1/$root_file"
}

plant_unlisted() { printf 'pub fn h<T: Real>(r: R) -> T {\n    T::from_computed(r.root)\n}\n' >> "$1/$fixture_file"; }
plant_unlisted_qualified() { printf 'pub fn h(r: R) -> Interval {\n    <Interval as Real>::from_computed(r.root)\n}\n' >> "$1/$fixture_file"; }
plant_unlisted_literal() { printf 'pub fn h<T: Real>() -> T {\n    T::from_computed(0.5)\n}\n' >> "$1/$fixture_file"; }
# A number read on a value view and entered again as the build's own
# (`crates/geom-core/README.md`, DL5.3: no `T` comes back).
plant_unlisted_value_view() { printf 'pub fn h<T: Decide>(c: &C<T>) -> T {\n    T::from_computed(c.value_view().eval_at(0.5).x.value_channel())\n}\n' >> "$1/$fixture_file"; }
plant_one_more_in_marked_fn() { sed -i 's/^pub fn f<T: Real>(foot: P) -> T {$/&\n    let _ = T::from_computed(foot.x);/' "$1/$fixture_file"; }
plant_unlisted_demo() {
  mkdir -p "$1/demos/tour/src"
  printf 'pub fn h<S: Real>(p: P) -> P2 {\n    p.map(S::from_computed)\n}\n' > "$1/demos/tour/src/main.rs"
}
plant_unlisted_other_crate() {
  mkdir -p "$1/crates/topo/src"
  printf 'pub fn h<T: Real>(t: f64) -> T {\n    T::from_computed(t)\n}\n' > "$1/crates/topo/src/lib.rs"
}
# A marker heads the statement before the site, not the site's own.
plant_marker_past_statement() {
  printf 'pub fn h<T: Real>(r: R) -> T {\n    // from_computed: owed(owed-row) — the root\n    let m = r.root;\n    T::from_computed(m)\n}\n' >> "$1/$fixture_file"
}
# A marker trailing the statement before the site is that statement's.
plant_marker_trailing_previous() {
  printf 'pub fn h<T: Real>(r: R) -> T {\n    let m = r.root; // from_computed: owed(owed-row) — the root\n    T::from_computed(m)\n}\n' >> "$1/$fixture_file"
}
plant_relabel() {
  printf 'pub fn h<T: Real>(r: R) -> T {\n    // from_computed: %s — says it is fine\n    T::from_computed(r.root)\n}\n' "$2" >> "$1/$fixture_file"
}
plant_relabel_door() { plant_relabel "$1" door; }
plant_relabel_place_step() { plant_relabel "$1" place-step; }
plant_relabel_scalar() { plant_relabel "$1" scalar; }
plant_public_place_step() { sed -i 's/^fn at_place/pub fn at_place/' "$1/$step_file"; }
plant_place_outside_step() { printf 'fn h<T: Real>(r: R) -> T {\n    T::from_place(r.root)\n}\n' >> "$1/$fixture_file"; }
plant_place_point_free() { printf 'fn h<T: Real>(v: V) -> W<T> {\n    v.map(T::from_place)\n}\n' >> "$1/$fixture_file"; }
plant_place_second_fn_in_step_file() { printf 'fn other<T: Real>(x: f64) -> T {\n    T::from_place(x)\n}\n' >> "$1/$step_file"; }
plant_place_free_fn() { printf 'pub fn from_place<T: Real>(x: f64) -> T {\n    T::from_place(x)\n}\n' >> "$1/$fixture_file"; }
plant_place_trait_default() { printf 'pub trait Q: Real {\n    fn from_place(x: f64) -> Self {\n        Self::from_place(x)\n    }\n}\n' >> "$1/$fixture_file"; }
plant_place_second_impl_in_step_file() { printf 'impl<T: Real> Z<T> {\n    fn at_place(&self, x: f64) -> T {\n        T::from_place(x)\n    }\n}\n' >> "$1/$step_file"; }
plant_place_static_after_step() { printf 'pub static S: fn(f64) -> f64 = |x| f64::from_place(x);\n' >> "$1/$step_file"; }
plant_place_macro_after_step() { printf '#[macro_export]\nmacro_rules! place {\n    ($x:expr) => {\n        T::from_place($x)\n    };\n}\n' >> "$1/$step_file"; }
plant_place_pub_const_step() { sed -i 's/^fn at_place/pub const fn at_place/' "$1/$step_file"; }
plant_place_pub_unsafe_step() { sed -i 's/^fn at_place/pub unsafe fn at_place/' "$1/$step_file"; }
plant_place_closure_step() { printf 'fn at_place<T: Real>() -> impl Fn(f64) -> T {\n    |x| T::from_place(x)\n}\n' > "$1/$step_file"; }
plant_found_unlisted() { plant_relabel "$1" found; }
plant_found_public() { sed -i 's/^fn at_foot/pub fn at_foot/' "$1/$found_file"; }
plant_found_gone() { sed -i 's/T::from_computed(x)/T::from_f64(x)/; /from_computed: found/d' "$1/$found_file"; }
plant_place_step_gone() { sed -i 's/T::from_place(x)/T::from_f64(x)/' "$1/$step_file"; }
plant_stale() { sed -i 's/T::from_computed($/foot_t(/' "$1/$fixture_file"; }
plant_stale_in_test() { sed -i 's/^    fn t() {/    \/\/ from_computed: owed(owed-row) — a test site needs none\n&/' "$1/$fixture_file"; }
plant_bad_class() { plant_relabel "$1" fine; }
plant_unlisted_entry_caller() { printf 'pub fn vacuous<T: Certifies>(c: &N) -> T {\n    geom_core::solved::admit_net(c, enter, |_| Ok(Limbs)).map(|a| a.into_parts().0)\n}\n' >> "$1/$net_file"; }
# Each word of the three walks, alone in its file.
plant_alone() {
  mkdir -p "$2/crates/topo/src"
  printf 'pub fn alone<T: Certifies>(c: &N) -> T {\n    %s\n}\n' "$1" > "$2/crates/topo/src/lib.rs"
}
plant_unlisted_entry_turbofish() { printf 'pub fn vacuous<T: Certifies>(c: &N) -> T {\n    admit_net::<T, _, _, _, _>(c, enter, check)\n}\n' >> "$1/$net_file"; }
plant_unlisted_certificate() { printf 'pub struct Nothing;\nimpl geom_core::solved::net_certificate_roster::Listed for Nothing {}\n' >> "$1/$net_file"; }
plant_entry_caller_gone() { sed -i 's/admit_net(c, enter/admit(c, enter/' "$1/$net_file"; }
plant_certificate_gone() { sed -i '/Listed for Limbs/d' "$1/$net_file"; }
plant_aliased_entry() { printf 'use geom_core::solved::admit_net as net_door;\npub fn vacuous<T: Certifies>(c: &N) -> T {\n    net_door(c, enter, check)\n}\n' >> "$1/$net_file"; }
plant_aliased_roster() { printf 'use geom_core::solved::net_certificate_roster as seal;\npub struct Nothing;\nimpl seal::Listed for Nothing {}\n' >> "$1/$net_file"; }
plant_imported_listed() { printf 'use geom_core::solved::net_certificate_roster::Listed;\npub struct Nothing;\nimpl Listed for Nothing {}\n' >> "$1/$net_file"; }
plant_entry_pointer() { printf 'pub fn door() {\n    let d = geom_core::solved::admit_net::<f64, N, M, B, E>;\n}\n' >> "$1/$net_file"; }
plant_entry_reexport() { printf 'pub use geom_core::solved::admit_net;\n' >> "$1/$net_file"; }
plant_unlisted_root() { printf 'fn still<T: StoresFoot>(t: T::Value) -> [T; 1] {\n    T::found([t], |t| t)\n}\n' >> "$1/$root_file"; }
plant_unlisted_root_wrapped() { printf 'fn still<T: StoresFoot>(t: T::Value) -> [T; 1] {\n    <T as geom::StoresFoot>::found::<1>(\n        [t],\n        |t| t,\n    )\n}\n' >> "$1/$root_file"; }
plant_root_pointer() { printf 'fn still<T: StoresFoot>() {\n    let door = T::found;\n}\n' >> "$1/$root_file"; }
plant_root_caller_gone() { sed -i 's/T::found(/T::sought(/' "$1/$root_file"; }
plant_empty_reason() { sed -i 's/ — a foot, owed$/ —/' "$1/$fixture_file"; }
plant_no_dash() { sed -i 's/ — a foot, owed$/ a foot, owed/' "$1/$fixture_file"; }
plant_missing_row() { sed -i 's/owed(owed-row)/owed(no-such-row)/' "$1/$fixture_file"; }
plant_closed_row() { printf -- '---\nid: owed-row\nstatus: closed\n---\n' > "$1/work/geom/owed-row.md"; }
plant_statusless_row() { printf -- '---\nid: owed-row\n---\n' > "$1/work/geom/owed-row.md"; }
plant_parked_row() { printf -- '---\nid: owed-row\nstatus: parked\n---\n' > "$1/work/geom/owed-row.md"; }
plant_near_misses() {
  {
    printf '// T::from_computed(x.lo()) in a comment\n'
    printf '/// from_computed: a doc comment is not a marker\n'
    printf '/// a `// from_computed: caller` marker quoted in prose is not one\n'
    printf 'pub const WHY: &str = "T::from_computed(x.lo())";\n'
    printf 'pub fn k<T: Real>() -> T { T::from_computedx(1.0) }\n'
    printf 'fn found(found: Vec<T>) -> usize { found.found(self.found) }\n'
    printf 'impl Real for Z {\n    fn from_computed(x: f64) -> Self { Z(x) }\n}\n'
  } >> "$1/$fixture_file"
}

from_computed_case() {
  local rule=$1; shift
  gate_selftest_case "$(gate_name) $rule: " "$@"
}

gate_selftest() {
  export FROM_COMPUTED_NET_FIXTURE=1
  gate_selftest_clean
  gate_selftest_without_tool awk "could not build the statement view"
  gate_selftest_case "FROM-COMPUTED UNMARKED: crates/topo/src/lib.rs:2: " plant_alone 'T::from_computed(c.root)'
  gate_selftest_case "FROM-COMPUTED PLACE: crates/topo/src/lib.rs:2: " plant_alone 'T::from_place(c.root)'
  gate_selftest_case "FROM-COMPUTED ENTRY: CALL crates/topo/src/lib.rs:alone " plant_alone 'admit_net(c, enter, check)'
  gate_selftest_case "FROM-COMPUTED ENTRY: NAME crates/topo/src/lib.rs:2: " plant_alone 'use geom_core::solved::net_certificate_roster as seal;'
  gate_selftest_case "FROM-COMPUTED ROOT: crates/topo/src/lib.rs:alone " plant_alone 'T::found([c.root], step)'
  from_computed_case ROOT plant_unlisted_root
  from_computed_case ROOT plant_unlisted_root_wrapped
  from_computed_case ROOT plant_root_pointer
  from_computed_case ROOT plant_root_caller_gone
  from_computed_case ENTRY plant_unlisted_entry_caller
  from_computed_case ENTRY plant_unlisted_entry_turbofish
  from_computed_case ENTRY plant_unlisted_certificate
  from_computed_case ENTRY plant_entry_caller_gone
  from_computed_case ENTRY plant_certificate_gone
  from_computed_case ENTRY plant_aliased_entry
  from_computed_case ENTRY plant_aliased_roster
  from_computed_case ENTRY plant_imported_listed
  from_computed_case ENTRY plant_entry_pointer
  from_computed_case ENTRY plant_entry_reexport
  from_computed_case UNMARKED plant_unlisted
  from_computed_case UNMARKED plant_unlisted_qualified
  from_computed_case UNMARKED plant_unlisted_literal
  from_computed_case UNMARKED plant_unlisted_value_view
  from_computed_case UNMARKED plant_one_more_in_marked_fn
  from_computed_case UNMARKED plant_unlisted_demo
  from_computed_case UNMARKED plant_unlisted_other_crate
  from_computed_case UNMARKED plant_marker_past_statement
  from_computed_case UNMARKED plant_marker_trailing_previous
  from_computed_case WHERE plant_relabel_door
  from_computed_case CLASS plant_relabel_place_step
  from_computed_case WHERE plant_relabel_scalar
  from_computed_case PLACE plant_public_place_step
  from_computed_case PLACE plant_place_outside_step
  from_computed_case PLACE plant_place_point_free
  from_computed_case PLACE plant_place_second_fn_in_step_file
  from_computed_case PLACE plant_place_step_gone
  from_computed_case PLACE plant_place_free_fn
  from_computed_case PLACE plant_place_trait_default
  from_computed_case PLACE plant_place_second_impl_in_step_file
  from_computed_case PLACE plant_place_static_after_step
  from_computed_case PLACE plant_place_macro_after_step
  from_computed_case PLACE plant_place_pub_const_step
  from_computed_case PLACE plant_place_pub_unsafe_step
  from_computed_case PLACE plant_place_closure_step
  from_computed_case WHERE plant_found_unlisted
  from_computed_case WHERE plant_found_public
  from_computed_case WHERE plant_found_gone
  from_computed_case STALE plant_stale
  from_computed_case STALE plant_stale_in_test
  from_computed_case CLASS plant_bad_class
  from_computed_case CLASS plant_empty_reason
  from_computed_case CLASS plant_no_dash
  from_computed_case CLASS plant_missing_row
  from_computed_case CLASS plant_closed_row
  from_computed_case CLASS plant_statusless_row
  gate_selftest_passes "a parked work item still owns its site" plant_parked_row
  gate_selftest_passes "a comment, a doc comment, a marker quoted in prose, a string literal, a longer name, a function and a method named found, and a definition in a marked file" \
    plant_near_misses
  printf '%s selftest OK: passes a clean fixture (a door, a place step, a scalar impl of each method, a wrapped owed call under a prose comment, a point-free owed use, two sites of one statement each with its own marker, a cfg(test) site) and a parked owner; fires UNMARKED on a computed call, a qualified call, a literal, a value read on a value view and entered again, one more site in a marked fn, a demo site, a site in another crate, a site whose marker heads the statement before and one whose marker trails it; WHERE on a new site marked door or scalar; PLACE on a public place step (bare, const and unsafe), a from_place call or a point-free use outside the listed step, a second fn in the step file and a second impl method of the listed name, a static and an exported macro after the step, a free fn and a trait default named from_place, a step returning a closure, and a listed step that calls it nowhere; WHERE on a found marker outside its list, a public found step and a listed found step that marks nothing; STALE on a marker whose site went away and one over test code; CLASS on an unknown class, the retired place-step class, an empty reason, a marker with no dash, and a missing, closed or statusless work item; passes every near miss; each of the five words alone in its file; ROOT on a caller of StoresFoot::found off its list (called, called by its trait with a turbofish, taken as a pointer) and on a listed caller that calls it nowhere; ENTRY on a net entry caller or a certificate off the roster (a turbofish call included), on a rostered caller or certificate that is gone, and on any other mention of either name (an aliased door, an aliased roster module, an imported Listed, a function pointer, a re-export); and stays RED when awk cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
