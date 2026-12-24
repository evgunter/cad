import subprocess,os,re
d='/home/user/cad-switch';p=d+'/crates/geom-brep/src/carrier_image.rs'
old=subprocess.run(['git','-C',d,'show','151dea16d:crates/geom-brep/src/carrier_image.rs'],capture_output=True,text=True).stdout
i=old.index('/// The image on the unit interval, on the wall as `wall` reads it.\n');j=old.index('\n}\n',old.index('fn build<T>(',i))+3
o=old[i:j].replace('fn build<T>(','fn build_old<T>(')
s=open(p).read()
k=s.index('fn build<T>(');b=s.index('{\n',s.index('CertifiedEnclosure,\n{',k))+2
s=s[:b]+'    if std::env::var_os("CAP_OLD_IMAGE").is_some() { return build_old(carrier, params, read, wall, band); }\n'+s[b:]
s=s.replace('/// The image on the unit interval, on the wall as `wall` reads it.\n',o+'\n/// The image on the unit interval, on the wall as `wall` reads it.\n',1)
open(p,'w').write(s)
# rows with an image, from sbase1
keep={}
for f in os.listdir('/tmp/claude-0/s/919140844830/scratchpad/runs/sbase1'):
    t=None
    for l in open('/tmp/claude-0/s/919140844830/scratchpad/runs/sbase1/'+f):
        w=l.split()
        if w[:1]==['T'] and len(w)>2:t=(w[1],w[2])
        if w[:2]==['D','carrier_image'] and t: keep.setdefault(t[0],set()).add(t[1]);break
n=d+'/.config/nextest.toml';c=open(n).read();c=re.sub(r"\n# picked\n.*",'',c,flags=re.S)
e=' | '.join(f"(binary_id({b}) & ({' | '.join('test(='+x+')' for x in sorted(v))}))" for b,v in keep.items())
c+="\n# picked\n[profile.picked]\ninherits = \"ci\"\ndefault-filter = '''"+e+"'''\nslow-timeout = { period = \"60s\", terminate-after = 1 }\n"
open(n,'w').write(c);print({b:len(v) for b,v in keep.items()})
