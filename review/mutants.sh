# run from the review worktree; t.sh is: with-build-slot.sh -- cargo test -p geom-brep --lib -- "$@"
. /root/.local/share/cad-work/ovoid/rev-q3-tmp/env.sh
T=/root/.local/share/cad-work/ovoid/rev-q3-tmp; C=crates/geom-brep/src/curve_pair.rs; P=crates/geom-brep/src/curve_pair/plane.rs
cp $C $T/C.bak; cp $P $T/P.bak
m() { name="$1"; file="$2"; python3 - "$file" "$3" "$4" <<'PY'
import sys
p,a,b=sys.argv[1:]; s=open(p).read(); assert s.count(a)>=1,(a,s.count(a)); open(p,'w').write(s.replace(a,b,1))
PY
[ $? = 0 ] || { echo "$name: NOT APPLIED"; return; }
bash $T/t.sh curve_pair --skip review_ --skip fuzz > $T/m.log 2>&1; echo "$name: $(grep -a 'test result\|^error' $T/m.log | head -2 | tr '\n' ' ') $(grep -a '\.\.\. FAILED' $T/m.log | awk '{print $2}' | sed 's/.*:://' | head -5 | tr '\n' ' ')"
cp $T/C.bak $C; cp $T/P.bak $P; }
m "gap past the band is no meeting" $C "(Ok(None), _) => Err(MeetFault::Unsettled(Unsettled::Meter {
                    row: MeetRead::PairGap.erased(),
                }))," "(Ok(None), _) => Ok(None),"
m "given ends ignored" $P "let Some(ends) = self.ends else" "let Some(ends) = self.ends.and(None::<[Point3<T>; 2]>) else"
m "chart uses carrier's ends" $P "let mut ends = edge.ends().map(|(_, q)| self.point(q));" "let mut ends = edge.ends().map(|(t, _)| self.point(edge.carrier().eval(t)));"
m "second edge's end dropped" $P ".or_else(|| end_of(b, m.on_b))" ".or_else(|| None)"
m "endless does nothing" $P "            ends: None,
            ..self.0" "            ..self.0"
m "EndOff never" $P "if first_road(Sign::Positive, || {" "if false && first_road(Sign::Positive, || {"
m "placed at the conic's centre" $P "self.point(at.origin()) + moved" "self.point(at.origin()) + moved * T::zero()"
m "line placed at its origin" $P "self.point(line.origin) + moved * mid" "self.point(line.origin) + moved * (mid * T::zero())"
