R='/tmp/claude-0/s/921102419590/scratchpad/wt2/crates/topo/src/'
P=R+'boolean/pinch.rs'; s=open(P).read()
def rep(a,b,n=1):
    global s
    assert s.count(a)==n,(s.count(a),a)
    s=s.replace(a,b)
s+='''
pub(super) fn mu(k: u32) -> bool { std::env::var("PINCH_MUTANT").is_ok_and(|v| v == k.to_string()) }
'''
rep("                Stands::Inside | Stands::Own => return Ok(true),","                Stands::Own if mu(1) => {}\n                Stands::Off if mu(12) => return Ok(true),\n                Stands::Tied if mu(17) => return Ok(true),\n                Stands::Inside | Stands::Own => return Ok(true),")
rep("                Stands::Off | Stands::Other => {}\n","")
rep("                Stands::Tied => {\n                    let off","                Stands::Off | Stands::Other => {}\n                Stands::Tied => {\n                    let off")
rep("band)?.is_none() {\n","band)?.is_none() && !mu(2) {\n")
rep("            On::Out => own(arc.out),","            On::Out if mu(3) => Stands::Own,\n            On::Out => own(arc.out),")
rep("        .map_or(Overlap::None, Overlap::At))","        .map_or(Overlap::None, |d| if mu(4) { Overlap::AsRead } else { Overlap::At(d) }))")
rep("all.extend(of_b.map(turned));","all.extend(of_b.map(|x| if mu(5) { x } else { turned(x) }));")
rep("            if tip || leaves.kept_with","            if mu(6) || tip || leaves.kept_with")
rep("                Stands::Off | Stands::Other => false,","                Stands::Off if mu(8) => true,\n                Stands::Inside if mu(7) => true,\n                Stands::Off | Stands::Other => false,")
rep("                if arc.out == arc.back || leaves","                if mu(13) || arc.out == arc.back || leaves")
rep("        self.0.iter().find_map(|(&(operand, _, face), read)| {","        if mu(9) { return None; }\n        self.0.iter().find_map(|(&(operand, _, face), read)| {")
rep("                Err(ArcsUnread::Unread(why)) => {","                Err(ArcsUnread::Unread(_)) if mu(14) => continue,\n                Err(ArcsUnread::Unread(why)) => {")
rep("&& ends.iter().any(|end| end.2)","&& (mu(15) || ends.iter().any(|end| end.2))")
rep("&& ends.iter().all(|end| end.1)","&& (if mu(16) { ends.iter().any(|end| end.1) } else { ends.iter().all(|end| end.1) })")
open(P,'w').write(s)
P=R+'link/arc.rs'; s=open(P).read()
rep("        None => Some((from * on.dot(to)","        None if std::env::var(\"PINCH_MUTANT\").is_ok_and(|v| v == \"10\") => Some((from + to).normalize()),\n        None => Some((from * on.dot(to)")
open(P,'w').write(s)
