import subprocess, sys, os
F='crates/geom-brep/src/curve_face/carrier_distance.rs'
S='/tmp/claude-0/s/500186217073/scratchpad'
orig=open(F).read()
M={
 'M1 run_reading reads the root of a line too': ('    let read = if reads_as_a_line(surface, carrier) {', '    let read = if false && reads_as_a_line(surface, carrier) {'),
 'M2 nearest approach decided inside the run still reads as the ends': ('        (Ok(Sign::Positive), Ok(Sign::Positive)) | (Ok(Sign::Negative), Ok(Sign::Negative)) => {', '        (Ok(Sign::Positive | Sign::Negative), Ok(Sign::Positive | Sign::Negative)) => {'),
 'M3 between reads its first parameter (the root) in place of the end': ('        match end_reading(surface, carrier, end, band) {', '        match end_reading(surface, carrier, root, band) {'),
 'M4 parallel arm answers Off where its bound is decided past the band': ('            Ok(_) => Pieces::Neither(open),', '            Ok(_) => Pieces::Off,'),
 'M5 run_on_plane reads a line at its end alone': ('    if carrier.as_line().is_some() {\n        let ends = [run.end, run.root];', '    if carrier.as_line().is_some() {\n        let ends = [run.end];'),
 'M6 nearest point within the zero answers On whatever the end read': ('        Ok(Sign::Zero) => return Some(as_the_ends),\n        Ok(Sign::Positive | Sign::Negative)', '        Ok(Sign::Zero) => return Some(Pieces::On),\n        Ok(Sign::Positive | Sign::Negative)'),
 'M8 run_on reads the end alone': ('    reading(surface, carrier, run, &[run.end, run.root], band) == RunReading::On', '    reading(surface, carrier, run, &[run.end], band) == RunReading::On'),
 'M9 between drops an end read in the gap': ('            RunReading::Uncertified(open) => line(open).unwrap_or_else(walked),', '            RunReading::Uncertified(_) => line(None).unwrap_or_else(walked),'),
 'M10 the parallel drift is not multiplied by the rate across the axis sign-insensitively: drift read from the root alone': ('        let drift = across * (run.end - run.root);', '        let drift = across * (run.end - run.end);'),
 'M11 run_reading reads the end alone for every carrier': ('    let read = if reads_as_a_line(surface, carrier) {', '    let read = if true {'),
 'M12 the nearest approach decided past the run still reads neither': ('''        (Ok(Sign::Positive), Ok(Sign::Positive)) | (Ok(Sign::Negative), Ok(Sign::Negative)) => {
            as_the_ends
        }
        _ =>''', '''        _ =>'''),
}
only = sys.argv[1:] 
for name,(a,b) in M.items():
    if only and not any(name.startswith(o) for o in only): continue
    assert orig.count(a)==1, name
    open(F,'w').write(orig.replace(a,b))
    env=dict(os.environ, CARGO_TARGET_DIR=S+'/target-head')
    r=subprocess.run(['cargo','nextest','run','--tests','--profile','ci','-p','geom-brep','-E', os.environ.get('MUT_FILTER','not test(zz_review)')],capture_output=True,text=True,env=env)
    out=r.stdout+r.stderr
    fails=sorted(set(l.split('] ')[-1].split(') ')[-1].strip() for l in out.splitlines() if l.strip().startswith('FAIL')))
    summ=[l.strip() for l in out.splitlines() if 'Summary' in l or l.startswith('error')]
    print('==',name,'\n  ',summ[-1:] , '\n   RED:' if fails else '\n   SURVIVES', *['\n     '+f for f in fails], flush=True)
open(F,'w').write(orig)
