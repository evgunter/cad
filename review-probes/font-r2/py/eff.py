import subprocess,page,glob
R='/home/user/review-font-r2-target/release/'
def raw(w,f,t):
    open('req.bin','wb').write(page.encode(open(f,'rb').read(),t)); subprocess.run([R+'hostile','raw',f,'-','req.bin',f'w/{w}.wasm','ans.bin'],check=True); d=page.decode(open('ans.bin','rb').read()); return d if isinstance(d,tuple) else (d['cap'],[(g[0],g[1],len(g[4])) for g in d['glyphs']])
J='/usr/share/fonts/truetype/jetbrains-mono/JetBrainsMono-Regular.ttf'
D='/root/.local/share/cad-work/review-font-r2/cad/crates/text-outlines/tests/fonts/NotoSansDevanagari-Regular.ttf'
C=D.replace('NotoSansDevanagari-Regular.ttf','Caladea-Regular.ttf')
for w,f,t in [('R-noexcuse',J,'->'),('R-quarter-half',J,'->'),('R-quarter-any','fonts/swapblank.ttf','abc'),('R-own','fonts/swapblank_wide.ttf','abc'),('R-emptyrun','fonts/deleted.ttf','b'),('R-vt',C,'a\x0b'),('R-ignorable',C,'a\u200b'),('R-lone','/usr/share/fonts/truetype/crosextra/Carlito-Bold.ttf','R')]:
    print(w,ascii(t),raw('R-none',f,t),'->',raw(w,f,t))
