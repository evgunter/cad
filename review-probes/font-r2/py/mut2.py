exec(open('/tmp/claude-0/s/247852690265/scratchpad/rev-font-r2/mut.py').read().split("host=[")[0])
import glob,shutil,tempfile
W=glob.glob(R+'crates/text-outlines/readers/*.wasm')[0]
def test():
    r=subprocess.run(['cargo','test','-q','-p','text-outlines','--lib','--','--skip','a_reader_is_named'],cwd=R,env=env,capture_output=True,text=True)
    o=r.stdout+r.stderr
    return 'SURVIVES' if r.returncode==0 else 'killed: '+', '.join(sorted(set(re.findall(r'^    (tests::\S+)$',o,re.M))) or [o[-200:].replace('\n',' ')])
print('sha published',subprocess.run(['sha256sum',W],capture_output=True,text=True).stdout[:12])
for d in ('harfrust-0.16.2','harfrust-0.12.0'):
    print('build',d,subprocess.run([R+'font-readers/build.sh',d,S+'w/x.wasm'],env=env,capture_output=True,text=True).stdout.strip()[:16],flush=True)
# a setting of the repository, and one of the machine
c=R+'.cargo/config.toml'; s=open(c).read()
open(c,'a').write('\n[profile.release]\nopt-level = 2\n')
try: print('repo config:',subprocess.run([R+'font-readers/build.sh','harfrust-0.16.2',S+'w/x.wasm'],env=env,capture_output=True,text=True).stdout[:12],flush=True)
finally: open(c,'w').write(s)
ch=tempfile.mkdtemp(dir=S); 
for n in ('registry','git'):
    if os.path.exists(os.path.expanduser('~/.cargo/'+n)): os.symlink(os.path.expanduser('~/.cargo/'+n),ch+'/'+n)
def bh(cfg):
    p=ch+'/config.toml'
    if cfg: open(p,'w').write(cfg)
    elif os.path.exists(p): os.remove(p)
    r=subprocess.run([R+'font-readers/build.sh','harfrust-0.16.2',S+'w/x.wasm'],env=dict(env,CARGO_HOME=ch),capture_output=True,text=True); return r.stdout[:12] or r.stderr[-200:]
print('own CARGO_HOME, no config:',bh(None),'| with opt-level 2:',bh('[profile.release]\nopt-level = 2\n'),flush=True)
print('baseline',test(),flush=True)
H=R+'crates/text-outlines/src/'; F=R+'font-readers/harfrust-0.16.2/src/'
host=[('run.rs','.tables(1)\n',''),('run.rs','.table_elements(caps.table)\n',''),('run.rs','if len > caps.answer {','if false {'),('run.rs','caps.memory - HEADS','caps.memory * 2'),
('run.rs','.compilation_mode(CompilationMode::Eager)','.compilation_mode(CompilationMode::Lazy)'),('run.rs','steps_for_a_byte: 4_000_000','steps_for_a_byte: 4_000_000_000'),('run.rs','answer: 64 << 20','answer: 1 << 14'),('run.rs','table: 10_000','table: 10'),('run.rs','table: 10_000','table: 1_000_000_000'),
('answer.rs','from.reverse();',''),('answer.rs','next == last || next.start','next.start'),('answer.rs','&& last.end == text.len()',''),('answer.rs','fraction > 32','fraction > 40'),('answer.rs',"| '\\u{1c}'..='\\u{1e}'",''),('answer.rs',"'\\u{a}'..='\\u{d}'","'\\u{a}'..='\\u{b}'"),
('readers.rs','hex.len() != 64','hex.len() < 64'),('readers.rs',"b'a'..=b'f' => Some(c - b'a' + 10)","b'a'..=b'g' => Some(c - b'a' + 10)")]
cargo=[('Cargo.toml','"portable-dispatch", "deterministic"]','"portable-dispatch"]')]
def go(root,f,a,b,build=False):
    s=open(root+f).read()
    if a not in s: print('NOT FOUND',a); return
    open(root+f,'w').write(s.replace(a,b,1))
    try:
        if build:
            r=subprocess.run([R+'font-readers/build.sh','harfrust-0.16.2',S+'w/m.wasm'],env=env,capture_output=True,text=True)
            if r.returncode: print(f,a[:50],'no build'); return
            shutil.copyfile(S+'w/m.wasm',W)
        print(f,'|',a[:60].replace('\n',''),'->',b[:40],'|',test(),flush=True)
    finally: open(root+f,'w').write(s)
for m in host: go(H,*m)
for m in cargo: go(R,*m)
orig=open(W,'rb').read()
reader=[('read.rs','letters.iter().any(itself)','false'),('read.rs','letters.iter().any(|&c| own.is_blank(c))','false'),('read.rs','letters.len() > 1 && !shown(at, &joined)','false'),('read.rs','left + usize::from(after)','left'),('read.rs','!letters.is_empty() && !shown(at, &one_letter)','!letters.is_empty()'),
('read.rs','if after == 1 { 0 }','if after == 0 { 0 }'),('read.rs','gone.min_by_key(|(_, from)| from.start)','gone.last()'),('outline.rs','.with_path_style(PathStyle::HarfBuzz)',''),('outline.rs','(1 << 21)','0'),('answer.rs','bits.trailing_zeros().min(FINEST)','0'),
('outline.rs','let open = |contour: &&Contour| !on_one_line(&left(pieces(contour)));','let open = |_: &&Contour| true;'),('outline.rs','times.retain(|_, times| *times != 0);',''),('outline.rs','None => self.fault = Some(Fault::None),','None => (),'),('text.rs',"| '\\u{1c}'..='\\u{1e}'",''),('text.rs',"                | '\\u{1d159}'\n",''),
('outline.rs','CffFontRef::new_cff2(bytes, upem).ok()','None'),('read.rs','.filter(|top| (1..1 << (FINEST + 20)).contains(top))','.filter(|top| *top > 0)'),('outline.rs','.round()','.floor()'),('library.rs','own.is_none() ||','')]
for m in reader:
    try: go(F,*m,build=True)
    finally: open(W,'wb').write(orig)
print('done')
