import sys
R=sys.argv[1]; m=sys.argv[2]
P=R+'/crates/geom-brep/src/curve_pair/pose.rs'; C=R+'/crates/geom-brep/src/curve_pair.rs'; Sp=R+'/crates/geom-brep/src/curve_pair/span.rs'
M={
'vert_first_only':(P,"if of_second { v.1 } else { v.0 }","v.0"),
'vert_never':(P,"ends.filter(move |&(end, _)| !named(end))","ends.filter(move |&(end, _)| !named(end) || of_second)"),
'swap_names_second':(P,"                EndCandidate {\n                    of_second,\n                    end,","                EndCandidate {\n                    of_second,\n                    end: if of_second { match end { SpanEnd::Start => SpanEnd::Stop, SpanEnd::Stop => SpanEnd::Start } } else { end },"),
'chord_off_carrier':(Sp,"let chord = Margin::norm3(self.ends.1 - self.ends.0);","let chord = Margin::norm3(self.carrier.eval(self.t1) - self.carrier.eval(self.t0));"),
'chord_off_record':(Sp,"let read = decide_reported(SpanRead::EndChord, chord, band);\n            if read.is_ok_and","let (read, _gone) = k_stats::detached(|| decide_reported(SpanRead::EndChord, chord, band));\n            if read.is_ok_and"),
'refusal_as_off':(C,"                read.map_err(|r| r.refused())\n            };\n            if of_second","                Ok(read.unwrap_or(None))\n            };\n            if of_second"),
'second_first':(P,"of(false).chain(of(true)).collect()","of(true).chain(of(false)).collect()"),
'asked_only_where_on':(C,"both(Ok(Some(a.own_end(end, band))), contact(b, at.tb))","contact(b, at.tb).map(|on| on.map(|on| (a.own_end(end, band), on)))"),
}
f,a,b=M[m]; s=open(f).read(); assert s.count(a)==1,(m,s.count(a)); open(f,'w').write(s.replace(a,b))
if m=='asked_only_where_on':
    s=open(f).read(); a="both(contact(a, at.ta), Ok(Some(b.own_end(end, band))))"; assert s.count(a)==1
    open(f,'w').write(s.replace(a,"contact(a, at.ta).map(|on| on.map(|on| (on, b.own_end(end, band))))"))
