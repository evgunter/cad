R='crates/topo/src/boolean/'
M=lambda k:'(std::env::var("REV_MUT").as_deref() == Ok("%s"))'%k
def sub(f,a,b):
    s=open(R+f).read(); assert s.count(a)==1,(f,a,s.count(a)); open(R+f,'w').write(s.replace(a,b))
N='nary.rs';P='solid_pairs.rs';Q='material.rs';O='ops.rs'
sub(P,'                PairStands::Undecided(why) => Some(why),\n            };','                PairStands::Undecided(_) if %s => continue,\n                PairStands::Undecided(why) => Some(why),\n            };'%M('F6'))
sub(N,'PairStands::Undecided(why) if pairs.within(pair, &reach) => {','PairStands::Undecided(why) if !%s && pairs.within(pair, &reach) => {'%M('G3'))
sub(Q,'if !moved.is_empty() {','if !moved.is_empty() && !%s {'%M('G7'))
sub(N,'let seat = seats.get(&pair).filter(|_| !overlaps);','let seat = seats.get(&pair).filter(|_| !overlaps || %s);'%M('G9'))
# the union's gate
sub(O,'if op == BooleanOp::Union {\n        fuses_no','if op == BooleanOp::Union && !%s {\n        fuses_no'%M('U0'))
sub(O,'''                    .filter(|pair| joined(pair) || pair.iter().any(|solid| !left.contains(solid)))''','''                    .filter(|pair| (joined(pair) && !%s) || (!%s && pair.iter().any(|solid| !left.contains(solid))) || %s)'''%(M('U1'),M('U2'),M('U3')))
sub(O,'''            ) if *of == operand => {
                let [x, y] = faces''','''            ) if *of == operand && !%s => {
                let [x, y] = faces'''%M('U4'))
sub(O,'PairStands::Undecided(_) if result.is_err() => continue,','PairStands::Undecided(_) if result.is_err() || %s => continue,'%M('U5'))
s=open(R+O).read(); a='let body = operands[operand.index()];\n        if body.solids().nth(1).is_none() {'
assert s.count(a)==1
s=s.replace(a,a.replace('is_none() {','is_none() || (operand == Operand::A && %s) || (operand == Operand::B && %s) {'%(M('U6'),M('U7'))))
a='''                if let Some(solid) = body.solid_of_face(f) {
                    held.entry'''
assert s.count(a)==1
s=s.replace(a,a.replace('body.solid_of_face(f) {','body.solid_of_face(f).filter(|_| !%s || rows.len() == 1) {'%M('U8')))
open(R+O,'w').write(s)
# the fix pass's other new code
sub(Q,'self.whole((tool, c), (fused, image)).then_some(image)','(%s || self.whole((tool, c), (fused, image))).then_some(image)'%M('V1'))
sub(Q,'            !self.many_edges.contains(&e) && (now == then','            (%s || !self.many_edges.contains(&e)) && (%s || now == then'%(M('V2'),M('V3')))
sub(Q,'self.held.get(&f).is_some_and(alone)\n','(%s || self.held.get(&f).is_some_and(alone))\n'%M('V4'))
sub(Q,'&& kept.collect::<Option<BTreeSet<_>>>() == Some(then)','&& (%s || kept.collect::<Option<BTreeSet<_>>>() == Some(then))'%M('V5'))
sub(N,'&& (seat.is_some() || by_seats_alone)','&& (seat.is_some() && !%s || by_seats_alone && !%s)'%(M('V6'),M('V7')))
