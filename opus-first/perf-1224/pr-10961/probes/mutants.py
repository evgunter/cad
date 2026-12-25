import sys, pathlib
root = pathlib.Path('/home/user/lanes/names-r2/crates/editor-core/src')
def sub(rel, old, new, count=1):
    p = root / rel
    s = p.read_text()
    assert s.count(old) == count, (rel, old, s.count(old))
    p.write_text(s.replace(old, new))
M = 'crate::names::r2_mutant'
sub('names/mod.rs', 'mod placed;', '''mod placed;
/// reviewer mutant switch
pub(crate) fn r2_mutant(n: u8) -> bool {
    static M: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *M.get_or_init(|| std::env::var("R2_MUTANT").ok().and_then(|s| s.parse().ok()).unwrap_or(0)) == n
}''')
# 1: the tool's names pass on too (a wrong seat)
sub('eval/wire.rs', 'seat: names::Seat::From(b.read),', f'seat: if {M}(1) {{ names::Seat::Continued }} else {{ names::Seat::From(b.read) }},')
# 11: the kept body is wrapped again
sub('eval/wire.rs', 'seat: names::Seat::Continued,', f'seat: if {M}(11) {{ names::Seat::From(from.read) }} else {{ names::Seat::Continued }},')
# 2: dropped mark
sub('names/placed.rs', '''    let Some(bare) = table.bare() else {
        return Ok(Arc::clone(table));
    };''', f'''    let Some(bare) = table.bare().filter(|_| !{M}(2)) else {{
        return Ok(Arc::clone(table));
    }};''')
# 3: doubled mark
sub('names/placed.rs', 'NameRef::new(self.part.marked(name.clone()))', f'if {M}(3) {{ NameRef::new(self.part.marked(NameRef::new(self.part.marked(name.clone())))) }} else {{ NameRef::new(self.part.marked(name.clone())) }}')
# 16: the mark never comes off
sub('names/placed.rs', '''        match name.path.split_first() {
            Some((RoleSeg::Copy(of), tail)) if name.node == self.instance => {''', f'''        match name.path.split_first() {{
            Some((RoleSeg::Copy(of), tail)) if name.node == self.instance && !{M}(16) => {{''')
# 7: a wrong half: the first of several stretches
sub('names/table.rs', '(Some((one, false)), None) => Some(Entry::Unique(*one)),', f'''(Some((one, false)), None) => Some(Entry::Unique(*one)),
            (Some((one, _)), _) if {M}(7) => Some(Entry::Unique(*one)),''')
# 4: a stale entry: a stretch that is gone is kept
sub('names/table.rs', '''                        if let Some(Entry::Unique(kept)) = own {
                            *stretches.entry(*kept).or_default() |= *more;
                        }''', f'''                        if let Some(Entry::Unique(kept)) = own {{
                            *stretches.entry(*kept).or_default() |= *more;
                        }} else if {M}(4) {{
                            *stretches.entry(*e).or_default() |= *more;
                        }}''')
# 6: a tie passed on as one
sub('names/table.rs', '.filter(|n| matches!(operand.entry_of(n), Some(Entry::Unique(_))));', f'.filter(|n| {M}(6) || matches!(operand.entry_of(n), Some(Entry::Unique(_))));')
# 9: the record ignored, the line asked
sub('names/table.rs', 'if let Some(left) = self.left.get(name) {', f'if let Some(left) = self.left.get(name).filter(|_| !{M}(9)) {{')
# 5: a missing entry for a shortened lone piece
sub('names/emit_topo.rs', '&& (lone == Lone::Piece || edges.len() > 1 || a.seat != Seat::Continued)', f'&& ((lone == Lone::Piece && !{M}(5)) || edges.len() > 1 || a.seat != Seat::Continued)')
# 13: what a cut of a piece minted is not keyed by the piece
sub('names/emit_union.rs', '''        if name.node == self.cut {
            return NameRef::new(self.keyed(name));
        }''', f'''        if {M}(13) {{
            return name.clone();
        }}
        if name.node == self.cut {{
            return NameRef::new(self.keyed(name));
        }}''')
# 12: a carry matched by its read alone
sub('names/successor.rs', 'if name.node == op && reads.contains(read)', f'if (name.node == op || {M}(12)) && reads.contains(read)')
print("applied")
# 14: paint follows a name through an operation that continues the body
sub('doc.rs', '''            if matches!(
                crate::names::verbatim_edge(self, node),
                Some(crate::names::VerbatimEdge::Continued { .. })
            ) {
                continue;
            }
            let outputs = self.outputs(id);''', f'''            if !{M}(14) && matches!(
                crate::names::verbatim_edge(self, node),
                Some(crate::names::VerbatimEdge::Continued {{ .. }})
            ) {{
                continue;
            }}
            let outputs = self.outputs(id);''')
# 15: a cut of several tools marks nothing of a placed part
sub('names/emit_union.rs', '''                let mut passed = match self.kept {
                    Some(bare) => bare.passed(of).name().clone(),''', f'''                let mut passed = match self.kept.filter(|_| !{M}(15)) {{
                    Some(bare) => bare.passed(of).name().clone(),''')
print("applied 2")
