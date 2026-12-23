"""Applies the face-pair door's outcome meter to a scratch checkout (not
product code), on top of the claim-types meter
(`analysis/oneround/claim-types/apply_meter.py`, run first): every call of
`topo::boolean::carrier_pair::verdict::read` is counted under the
predicate `face_pair_door` by its outcome (One, Two, TwoKinds, InBand,
Escalated, Outside, Unread, and, where the checkout has
`CoincidenceMeasure::Unread`, Unread_inside: in band with no point known
inside the quoted face; where it has `PairUnread::InsideDisagrees`,
InsideDisagrees: a point placed inside a face stands past the band off the face's own
cover), in the same per-process files. The base's
`PairVerdict::Apart` counts as Two. Usage: door_meter.py <checkout>"""
import os
import sys
root = sys.argv[1]
if not os.path.isfile(os.path.join(root, '.git')):
    sys.exit(f"door_meter.py: {root} is not a linked worktree")
p = root + '/crates/geom-core/src/k_stats.rs'
s = open(p).read()
assert 'mod ct_meter {' in s, "apply the claim-types meter first"
s = s.replace('mod ct_meter {', 'pub mod ct_meter {', 1)
# The meter's own `note`: the first one inside `ct_meter` (another module
# of k_stats.rs has a `pub(super) fn note(` of its own, above it).
at = s.index('pub mod ct_meter {')
s = s[:at] + s[at:].replace('    pub(super) fn note(', '    pub fn note(', 1)
open(p, 'w').write(s)
p = root + '/crates/topo/src/boolean/carrier_pair/verdict.rs'
s = open(p).read()
old = 'pub(super) fn read<T: ScalarLanes>('
assert s.count(old) == 1
s = s.replace(old, 'fn read_inner<T: ScalarLanes>(', 1)
two = 'Two' if 'PairVerdict::Two(' in s or 'Two(SomeNonzero' in s else 'Apart'
eq = open(root + '/crates/geom-brep/src/carrier_eq.rs').read()
inside = (
    '            Ok(Err(CarrierEqError::Undecided {\n'
    '                coincidence: geom_brep::CoincidenceMeasure::Unread(_), ..\n'
    '            })) => "Unread_inside",\n'
    if '    Unread(' in eq else ''
)
disagrees = (
    '            Err(PairUnread::InsideDisagrees { .. }) => "InsideDisagrees",\n'
    if 'InsideDisagrees {' in open(root + '/crates/topo/src/boolean/carrier_pair.rs').read() else ''
)
s += f'''
/// METER (not product code): the door's outcome per call.
pub(super) fn read<T: ScalarLanes>(
    a: (Seat<'_, T>, FaceKey),
    b: (Seat<'_, T>, FaceKey),
    over: &Over<'_>,
    band: Band,
) -> Result<Result<PairVerdict<T>, CarrierEqError>, PairUnread> {{
    let out = read_inner(a, b, over, band);
    geom_core::k_stats::ct_meter::note(
        "face_pair_door",
        match &out {{
            Ok(Ok(PairVerdict::One(_))) => "One",
            Ok(Ok(PairVerdict::{two}(_))) => "Two",
            Ok(Ok(PairVerdict::TwoKinds)) => "TwoKinds",
{inside}            Ok(Err(CarrierEqError::Undecided {{ .. }})) => "InBand",
            Ok(Err(CarrierEqError::Escalated {{ .. }})) => "Escalated",
            Err(PairUnread::OutsideInventory) => "Outside",
            Err(PairUnread::Extent(_)) => "Unread",
{disagrees}        }},
    );
    out
}}
'''
open(p, 'w').write(s)
print(f"door meter applied ({two} counts as Two)")
