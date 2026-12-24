import subprocess,shutil,os,re
R=os.path.expanduser('~/.local/share/cad-work/review-font-r2/cad/')
S='/tmp/claude-0/s/247852690265/scratchpad/rev-font-r2/'
W=R+'crates/text-outlines/readers/117c95e6e875b69731a9d1b44a66d901c219abe001a6d23aec88472f02132ae2.wasm'
env=dict(os.environ,CARGO_TARGET_DIR='/home/user/review-font-r2-target',CARGO_INCREMENTAL='0')
H=R+'crates/text-outlines/src/'; F=R+'font-readers/harfrust-0.16.2/src/'
host=[('H-start','run.rs','.allow_start_fn(false)','.allow_start_fn(true)'),
('H-lazy','run.rs','CompilationMode::Eager','CompilationMode::Lazy'),
('H-stackbytes','run.rs','            .set_max_stack_height(DEPTH_BYTES)\n',''),
('H-steps100M','run.rs','steps: 10_000_000_000','steps: 100_000_000'),
('H-mem8M','run.rs','memory: 512 << 20','memory: 8 << 20'),
('H-nolimit-growtrap','run.rs','.trap_on_grow_failure(true)','.trap_on_grow_failure(false)'),
('H-code11','answer.rs','11 => Refusal::LibraryLimit,\n',''),
('H-code8as6','answer.rs','8 => Refusal::NumberDoesNotFit','8 => Refusal::NoOutline'),
('H-tablemulti','run.rs','.wasm_multi_memory(false)','.wasm_multi_memory(true)'),
('H-alone','answer.rs','let alone = answer.len() == field.rest.len() + 8;','let alone = true;'),
('H-bound','answer.rs','count.unsigned_abs() < 1 << 53','count.unsigned_abs() < 1 << 60'),
('H-place','answer.rs','9 => Refusal::LineBreak { at: self.place()? }','9 => Refusal::LineBreak { at: self.word()? as usize }')]
reader=[('R-none',None,None,None),
('R-quarter-any','read.rs','over >= 0 && over >= (right - left) / 4','true'),
('R-quarter-half','read.rs','(right - left) / 4','(right - left) * 9 / 10'),
('R-own','read.rs','if own || !around','if !around'),
('R-noexcuse','read.rs','(other.from == glyph.from || inks(other, glyph))','(other.from == glyph.from)'),
('R-Hheight','read.rs',"let contours = outline::outline(&font.outline_glyphs(), nominal(font, 'H')?).ok()?;","let contours = outline::outline(&font.outline_glyphs(), nominal(font, 'x')?).ok()?;"),
('R-noreverse','read.rs','runs.reverse();',''),
('R-emptyrun','read.rs','if glyphs.is_empty() && shown(&run).next().is_some()','if false && glyphs.is_empty() && shown(&run).next().is_some()'),
('R-vt','text.rs',"'\\u{b}' | '\\u{c}' | '\\u{2028}'","'\\u{2028}'"),
('R-ignorable','text.rs',"                | '\\u{200b}'..='\\u{200f}'\n",''),
('R-joined','read.rs','if a.start < b.start { left + 1 } else { left }','left'),
('R-lone','outline.rs','if !contour.segments.is_empty() {','if true {')]
def test(filt=()):
    r=subprocess.run(['cargo','test','-q','-p','text-outlines','--lib','--',*filt],cwd=R,env=env,capture_output=True,text=True)
    o=r.stdout+r.stderr
    return 'survives' if r.returncode==0 else 'killed by '+', '.join(sorted(set(re.findall(r'^    (tests::\S+)$',o,re.M))) or [o[-300:]])
def native():
    r=subprocess.run(['cargo','test','-q','--locked'],cwd=R+'font-readers/native-check',env=env,capture_output=True,text=True)
    return 'native ok' if r.returncode==0 else 'native RED '+(re.findall(r'panicked.*\n(.*)',r.stdout+r.stderr) or [(r.stdout+r.stderr)[-300:]])[0][:120]
print('baseline',test(),native(),flush=True)
for n,f,a,b in host:
    s=open(H+f).read(); assert a in s,n
    open(H+f,'w').write(s.replace(a,b,1))
    try: print(n,test(),flush=True)
    finally: open(H+f,'w').write(s)
orig=open(W,'rb').read()
for n,f,a,b in reader:
    if f: s=open(F+f).read(); assert a in s,n; open(F+f,'w').write(s.replace(a,b,1))
    try:
        r=subprocess.run([R+'font-readers/build.sh','harfrust-0.16.2',S+'w/m.wasm'],env=env,capture_output=True,text=True)
        if r.returncode: print(n,'no build',r.stderr[-300:]); continue
        shutil.copy(S+'w/m.wasm',W); shutil.copy(S+'w/m.wasm',S+f'w/{n}.wasm')
        print(n,r.stdout.strip()[:12],test(['--skip','a_reader_is_named']),'|',native(),flush=True)
    finally:
        if f: open(F+f,'w').write(s)
        open(W,'wb').write(orig)
