import subprocess,os,re,sys
W="/root/.local/share/cad-work/review-thread-call"; F=W+"/cad/crates/pncad/src/thread.rs"
base=open(F).read()
LEFT=[("""                (crest, NONE),
                (crest, pitches(1.0 / 8.0)),
                (root, pitches(7.0 / 16.0)),
                (root, pitches(11.0 / 16.0)),
                (crest, pitches(1.0)),""","""                (crest, NONE),
                (crest, pitches(-1.0 / 8.0)),
                (root, pitches(-7.0 / 16.0)),
                (root, pitches(-11.0 / 16.0)),
                (crest, pitches(-1.0)),"""),("self.formula(pitches(1.0))?, self.formula(height)?","self.formula(pitches(-1.0))?, self.formula(height)?")]
M=[("baseline",[]),("left-handed",LEFT),
("depth 17/24 H (0.6134)",[("0.541_265_877_365_274","0.613_434_661_014")]),
("depth 0.50",[("0.541_265_877_365_274","0.5")]),
("leaning flanks (root flat moved 1/16 P: 24 and 36 deg)",[("pitches(7.0 / 16.0)","pitches(6.0 / 16.0)"),("pitches(11.0 / 16.0)","pitches(10.0 / 16.0)")]),
("crest and root flats swapped sizes: crest 1/4, root 1/8",[("(crest, pitches(1.0 / 8.0))","(crest, pitches(1.0 / 4.0))"),("pitches(7.0 / 16.0)","pitches(9.0 / 16.0)")]),
("tap starts .3 P lower (shallower mouth)",[("let zero = self.slid(end, -PAST)?;","let zero = self.slid(end, -0.3)?;")]),
("tap starts .5 P higher (too shallow)",[("let zero = self.slid(end, -PAST)?;","let zero = self.slid(end, -1.1)?;")]),
("tap half as long",[("""            fits: 0.5,
            ..NONE
        };
        let height = Sum {
            lengths: 1.0,""","""            fits: 0.5,
            ..NONE
        };
        let height = Sum {
            lengths: 0.8,""")]),
("die's thread stops in the ring (height PAST)",[("..pitches(PAST + 1.0)","..pitches(PAST)")]),
("die moved down .3 P",[("top)), axis), -PAST)?","top)), axis), -0.3)?")]),
("hole least: one depth of two",[("pitches: -2.0 * DEPTH,","pitches: -1.0 * DEPTH,")]),
("hole least: no clearance",[("pitches: -2.0 * DEPTH,\n            fits: 1.0,","pitches: -2.0 * DEPTH,\n            fits: 0.0,")]),
("shank least: no clearance",[("""        Threading::Shank => Sum {
            fits: -1.0,""","""        Threading::Shank => Sum {
            fits: 0.0,""")]),
("most: 1.1 diameters",[("(AssertionRelation::AtMost, major)","(AssertionRelation::AtMost, Sum { diameters: 1.1, ..NONE })")]),
("second corner reads the first",[("let [one, two] = tool.deepest.map(corner);","let [one, _] = tool.deepest.clone().map(&corner); let [two, _] = tool.deepest.map(&corner);")]),
("RING .51",[("const RING: f64 = 0.6;","const RING: f64 = 0.51;")]),
]
env=dict(os.environ,CARGO_TARGET_DIR=W+"/target",CARGO_PROFILE_TEST_DEBUG="0",CARGO_PROFILE_DEV_DEBUG="0",CARGO_INCREMENTAL="0",CARGO_BUILD_JOBS="3")
env.update(CARGO_PROFILE_DEV_OPT_LEVEL="1",CARGO_PROFILE_TEST_OPT_LEVEL="1") if "--o1" in sys.argv else None
try:
    for n,reps in M:
        s=base
        for a,b in reps:
            assert s.count(a)==1,(n,a,s.count(a)); s=s.replace(a,b)
        if "--check" in sys.argv: continue
        open(F,"w").write(s)
        p=subprocess.run(["cargo","test","-q","-p","pncad","--test","all","a_thread_is_cut_from_its_size"],cwd=W+"/cad",env=env,capture_output=True,text=True)
        o=p.stdout+p.stderr
        r=re.findall(r"test result.*",o); bad=sorted(set(re.findall(r"^    (?:\w+::)*(\w+)$",o,re.M)))
        print("MUT",n,"=>",r or o[-1500:],bad,flush=True)
finally: open(F,"w").write(base)
