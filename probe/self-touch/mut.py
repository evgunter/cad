P='/tmp/claude-0/s/921102419590/scratchpad/wt2/crates/topo/src/boolean/pinch.rs'; s=open(P).read()
def rep(a,b,n=1):
    global s
    assert s.count(a)==n,(s.count(a),a)
    s=s.replace(a,b)
s+='''
pub(super) fn mu(k: u32) -> bool { std::env::var("PINCH_MUTANT").is_ok_and(|v| v == k.to_string()) }
'''
rep("                On::Inside | On::Ends => true,\n","                On::Inside | On::Ends => true,\n                _ if mu(1) => false,\n")
rep("band)?.is_none() {\n","band)?.is_none() && !mu(2) {\n")
rep("                On::Inside | On::Out => arc.out == k,","                On::Out if mu(3) => true,\n                On::Inside | On::Out => arc.out == k,")
rep("        .map_or(Overlap::None, Overlap::At))","        .map_or(Overlap::None, |d| if mu(4) { Overlap::AsRead } else { Overlap::At(d) }))")
rep("all.extend(of_b.map(turned));","all.extend(of_b.map(|x| if mu(5) { x } else { turned(x) }));")
rep("            if tip || leaves.kept_with","            if mu(6) || tip || leaves.kept_with")
rep("On::Ends if pinched.bends_apart(arc) =>","On::Ends if !mu(13) && pinched.bends_apart(arc) =>")
rep("                On::Inside if ends[0] != ends[1] =>","                On::Inside if ends[0] != ends[1] && !mu(7) =>")
rep("                On::Inside | On::Out => arc.out == k,","                On::Inside if mu(7) => true,\n                On::Inside | On::Out => arc.out == k,")
rep("        self.0.iter().find_map(|(&(operand, _, face), read)| {","        if mu(9) { return None; }\n        self.0.iter().find_map(|(&(operand, _, face), read)| {")
rep("                On::Off => continue,","                On::Off if mu(8) => true,\n                On::Off => continue,")
rep("        for ((operand, vertex), star) in stars {\n            let Ok(star) = star else { continue };","        if mu(11) { return Ok(()); }\n        for ((operand, vertex), star) in stars {\n            let Ok(star) = star else { continue };")
rep("                On::Off => false,","                On::Off => mu(12),")
open(P,'w').write(s)
P='/tmp/claude-0/s/921102419590/scratchpad/wt2/crates/topo/src/link/arc.rs'; s=open(P).read()
rep("        None => Some((from * on.dot(to)","        None if std::env::var(\"PINCH_MUTANT\").is_ok_and(|v| v == \"10\") => Some((from + to).normalize()),\n        None => Some((from * on.dot(to)")
open(P,'w').write(s)
