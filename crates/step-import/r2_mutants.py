import sys
root='/root/.local/share/cad-work/review-11528-r2/'
p=root+'crates/topo/src/shell/outline.rs'
s=open(p).read()
def rep(a,b,n=1):
    global s
    assert s.count(a)>=1,(a)
    s=s.replace(a,b,n)
rep('''    Ok(cuts)
}
''','''    if super::r2_mut("drop") { cuts.pop(); }
    if super::r2_mut("swap") && cuts.len() > 1 { let (a, b) = (cuts[0].hollow, cuts[1].hollow); cuts[0].hollow = b; cuts[1].hollow = a; }
    if super::r2_mut("enters") { for c in &mut cuts { c.enters = !c.enters; } }
    Ok(cuts)
}
''')
rep('''                    Sign::Positive => {
                        slot = i;
                        break;
                    }''','''                    Sign::Positive if !super::r2_mut("order") => {
                        slot = i;
                        break;
                    }
                    Sign::Positive => {}''')
rep('''EntityId::Face).sense != sense {''','''EntityId::Face).sense != sense && !super::r2_mut("sense") {''')
rep('''            let mut piece = RimPiece {
                face,
                of,''','''            let mut piece = RimPiece {
                face,
                of: if super::r2_mut("of") { of.other() } else { of },''')
rep('''                enters: way.enters,
        });''','''                enters: way.enters,
        });''') if False else None
open(p,'w').write(s)
p=root+'crates/topo/src/shell.rs'
s=open(p).read()
rep('''mod outline;
''','''mod outline;

pub(crate) fn r2_mut(which: &str) -> bool {
    std::env::var("R2_MUT").is_ok_and(|v| v == which)
}
''')
rep('''        Some(FaceContainment::In) => RimOutline::Opened,
        Some(FaceContainment::Out) => RimOutline::Hollow,''','''        _ if r2_mut("always_opened") => RimOutline::Opened,
        _ if r2_mut("always_hollow") => RimOutline::Hollow,
        Some(FaceContainment::In) if r2_mut("in_out") => RimOutline::Hollow,
        Some(FaceContainment::Out) if r2_mut("in_out") => RimOutline::Opened,
        Some(FaceContainment::In) => RimOutline::Opened,
        Some(FaceContainment::Out) => RimOutline::Hollow,''')
rep('''cuts.is_empty() && inside(outlines.hollow) != given;
''','''cuts.is_empty() && inside(outlines.hollow) != given && !r2_mut("hole_given");
''')
open(p,'w').write(s)
p=root+'crates/editor-core/src/names/emit_shell.rs'
s=open(p).read()
rep('''(edges, twin) in [(&piece.edges, false), (&piece.hollow_edges, true)] {''','''(edges, twin) in [(&piece.edges, false), (&piece.hollow_edges, true)] {
                if twin && std::env::var("R2_MUT").is_ok_and(|v| v == "nohollow") { continue; }''')
rep('''                enters: at.enters,''','''                enters: at.enters || std::env::var("R2_MUT").is_ok_and(|v| v == "enters1"),''')
open(p,'w').write(s)
