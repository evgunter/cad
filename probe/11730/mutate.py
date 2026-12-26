# Puts the review's mutants behind R_MUT (1..4) in one tree; unset, the code is the PR's.
import sys
root=sys.argv[1]+'/crates/geom-brep/src/'
p=root+'contact.rs'; s=open(p).read()
def rep(s,a,b):
    assert s.count(a)==1,(s.count(a),a); return s.replace(a,b)
s=rep(s,"pub(crate) fn touch<T: Decide>(","""/// Which mutant runs (review only).
pub(crate) fn r_mut() -> u8 {
    static M: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *M.get_or_init(|| std::env::var("R_MUT").ok().and_then(|m| m.parse().ok()).unwrap_or(0))
}
pub(crate) fn touch<T: Decide>(""")
s=rep(s,"    let within = geom_core::k_stats::asked_bare(ContactRead::Touch, || {","""    if r_mut() == 1 {
        return bound_or_identity(ContactRead::Touch, bound, identity, margin, band);
    }
    let within = geom_core::k_stats::asked_bare(ContactRead::Touch, || {""")
s=rep(s,"""    let read = sealed(bound);
    if let (Err(_), Some(identity)) = (read.look(), identity) {""","""    if r_mut() == 2 && let Some(identity) = identity {
        let first = sealed(|| Some(crate::dihedral::decide_magnitude(name, Margin::of(margin()?.free_identity(identity)), band)));
        if matches!(first.look(), Some(Ok(Magnitude::Zero))) {
            let _first = first.splice();
            return Ok(Magnitude::Zero);
        }
        let _no = first.dropped_under("F84");
        return bound();
    }
    let read = sealed(bound);
    if let (Err(_), Some(identity)) = (read.look(), identity) {""")
s=rep(s,"""        let _unproven = proven.dropped_under("F84");""","""        if r_mut() == 3 && matches!(proven.look(), Some(Err(_))) {
            let Some(Err(cause)) = proven.splice() else { unreachable!() };
            let _bound = read.dropped_under("F84");
            return Err(cause.erased());
        }
        let _unproven = proven.dropped_under("F84");""")
open(p,'w').write(s)
p=root+'reach.rs'; s=open(p).read()
s=rep(s,"""            )
        })
        // This verdict is the answer's only record: a splice that dropped
        // it would let two runs answer differently unseen.
        .superseded();""","""            )
        });
        let binds = if crate::contact::r_mut() == 4 { binds.splice() } else { binds.superseded() };""")
open(p,'w').write(s)
