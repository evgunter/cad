import re
R='crates/topo/src/'
M='(std::env::var("REV_MUT").as_deref() == Ok("%s"))'
def sub(f,a,b,n=1):
    s=open(R+f).read(); assert s.count(a)>=1,(f,a); assert n==0 or s.count(a)==n,(f,a,s.count(a)); open(R+f,'w').write(s.replace(a,b))
m=lambda k:M%k
N='boolean/nary.rs'; P='boolean/solid_pairs.rs'; S='solid_contain.rs'; Q='boolean/material.rs'
sub(N,'if !pairs.meet_at(pair, &reach) {','if !%s && !pairs.meet_at(pair, &reach) {'%m('F2'))
sub(S,'if side == Ok(SolidContainment::In) {\n                    left.clear','if !%s && side == Ok(SolidContainment::In) {\n                    left.clear'%m('F3'))
sub(S,'let asked = self.solids().filter(|(solid, _)| reached.contains(solid));','let asked = self.solids().filter(|(solid, _)| %s || reached.contains(solid));'%m('F4'))
sub(P,'''                PairStands::Undecided(why) => Some(why),
            };''','''                PairStands::Undecided(_) if %s => continue,
                PairStands::Undecided(why) => Some(why),
            };'''%m('F6'))
sub(N,'''            PairStands::Apart | PairStands::Touching => {
                overlap.insert(pair, false);
            }''','''            PairStands::Touching if %s => {
                overlap.insert(pair, true);
                joined.push(pair);
            }
            PairStands::Apart | PairStands::Touching => {
                overlap.insert(pair, false);
            }'''%m('F9'))
sub(N,'let mut spends = false;','let mut spends = %s;'%m('F10'))
sub(P,'if self.separation.certify(pair[0], pair[1]).is_ok() {','if !%s && self.separation.certify(pair[0], pair[1]).is_ok() {'%m('F11'))
sub(N,'lost = ','lost = ',0) if 0 else None
sub(Q,'            lost = lost_after(lost, step)?;','            lost = lost_after(lost, step)?;\n            if %s { lost.clear(); }'%m('L1'))
sub(S,'for undecided in &left {\n            undecided.stand();','for undecided in left.iter().filter(|_| !%s) {\n            undecided.stand();'%m('U1'))
sub(S,'                undecided = true;\n','                undecided = !%s;\n'%m('O1'))
sub('boolean/discard.rs','turned: !self.turned,','turned: self.turned == %s,'%m('T1'))
sub(P,'if self.separation.part_no_deeper(pair[0], pair[1]) {','if !%s && self.separation.part_no_deeper(pair[0], pair[1]) {'%m('G2'))
sub(N,'if pairs.within(pair, &reach) {\n                    return Err(undecided','if !%s && pairs.within(pair, &reach) {\n                    return Err(undecided'%m('G3'))
sub('boolean/ops.rs','if op != BooleanOp::Union && several(a) {','if op != BooleanOp::Union && several(a) && !(op == BooleanOp::Intersect && %s) && !(op == BooleanOp::Subtract && %s) {'%(m('G5'),m('G1')))
sub('boolean/ops.rs','if op == BooleanOp::Intersect && several(b) {','if op == BooleanOp::Intersect && several(b) && !%s {'%m('G4'))
sub(N,'if op == NaryOp::Union {\n        return Ok(());','if op == NaryOp::Union || %s {\n        return Ok(());'%m('G6'))
sub(Q,'if !moved.is_empty() {','if !moved.is_empty() && !%s {'%m('G7'))
sub(P,'self.shares(pair, reach, |thick| thick <= self.sheet)','self.shares(pair, reach, |thick| if %s { thick < 0.0 } else { thick <= self.sheet })'%m('G8'))
sub(N,'seats.get(&pair).filter(|_| !overlaps)','seats.get(&pair).filter(|_| !overlaps || %s)'%m('G9'))
sub(N,'if !overlaps && pairs.apart_by_boxes(pair) {','if !overlaps && (%s || pairs.apart_by_boxes(pair)) {'%m('G10'))
sub(N,'.filter(|(pair, _)| !spent(pair))','.filter(|(pair, _)| !spent(pair) || %s)'%m('G11'))
sub(S,'Err(e) if e.is_uncrossed_face() => self','Err(e) if !%s && e.is_uncrossed_face() => self'%m('G12'))
sub(Q,'.filter(|(pair, _)| *pair == [x, y] || *pair == [y, x])','.filter(|(pair, _)| %s || *pair == [x, y] || *pair == [y, x])'%m('G13'))
sub(P,'''            Ok(BooleanResult::Empty) => PairStands::Touching,''','''            Ok(BooleanResult::Empty) if %s => PairStands::Overlapping,
            Ok(BooleanResult::Empty) => PairStands::Touching,'''%m('G14'))
# rung 2 overlap verdict ignored: records or a clear census taken as touching
sub(P,'if of_the_pair.any(|overlap| overlap) {','if !%s && of_the_pair.any(|overlap| overlap) {'%m('G15'))
# a pair holding a record is taken as touching
sub(P,'        let mut of_the_pair = self\n','        if %s && !self.records_of(&[i, j]).is_empty() { return Ok(PairStands::Touching); }\n        let mut of_the_pair = self\n'%m('G16'))
# JoinDesync UNREAD told apart
s=open(R+Q).read(); parts=s.split('#[cfg(test)]\nmod tests')
head=parts[0]; i=0
def f(mm):
    global i; i+=1; return 'BooleanError::JoinDesync { what: concat!("SITE %d line ", line!()) }'%i
head=head.replace('let unread = || BooleanError::JoinDesync { what: UNREAD };','')
head=re.sub(r'Err\(unread\(\)\)',lambda x:'Err(%s)'%f(x),head)
head=re.sub(r'ok_or_else\(unread\)',lambda x:'ok_or_else(|| %s)'%f(x),head)
head=re.sub(r'map_err\(\|_\| unread\(\)\)',lambda x:'map_err(|_| %s)'%f(x),head)
head=re.sub(r'\|_\| unread\(\),',lambda x:'|_| %s,'%f(x),head)
head=re.sub(r'BooleanError::JoinDesync \{ what: UNREAD \}',f,head)
open(R+Q,'w').write('#[cfg(test)]\nmod tests'.join([head]+parts[1:]))
