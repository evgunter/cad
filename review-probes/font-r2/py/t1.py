import subprocess,glob,os,sys
from lib import ask
import page
from fontTools.ttLib import TTFont
C='/root/.local/share/cad-work/review-font-r2/cad/crates/text-outlines/'
F=C+'tests/fonts/'
W=glob.glob(C+'readers/*.wasm')[0]
R='/home/user/review-font-r2-target/release/'
# page-only encoder/decoder against the host
for f,t in [('Caladea-Regular.ttf','AVATAR To'),('NotoNaskhArabic-Regular.ttf','سلام'),('NotoSansDevanagari-Regular.ttf','क्षि'),('Cantarell-Regular.otf','fix')]:
    open('req.bin','wb').write(page.encode(open(F+f,'rb').read(),t))
    subprocess.run([R+'hostile','raw',F+f,'-','req.bin',W,'ans.bin'],check=True)
    d=page.decode(open('ans.bin','rb').read()); a=ask([(F+f,t)])[0]
    print(f,'page decode == host:',d['glyphs']==a['glyphs'] and d['upem']==a['upem'] and d['cap']==a['cap'])
def raw(b):
    open('req.bin','wb').write(b); subprocess.run([R+'hostile','raw',F+'Caladea-Regular.ttf','-','req.bin',W,'ans.bin'],check=True); return page.decode(open('ans.bin','rb').read())
font=open(F+'Caladea-Regular.ttf','rb').read()
r=page.record
print('text only',raw(r([(2,b'a')])),'dir field',raw(r([(1,font),(2,b'a'),(3,b'\1\0\0\0')])),'swapped',raw(r([(2,b'a'),(1,font)])),'badutf8',raw(r([(1,font),(2,b'\xff')])),'tag0',raw(r([(0,b''),(1,font),(2,b'a')])),'empty',raw(b''))
# zeroed blocks in one letter of a real font
t=TTFont(F+'Caladea-Regular.ttf'); loca=t['loca']; gid=t.getGlyphID(t.getBestCmap()[ord('B')]); g0=t.reader.tables['glyf'].offset
s,e=loca[gid],loca[gid+1]
g=t['glyf'][t.getBestCmap()[ord('B')]]; il=len(g.program.getBytecode()) if hasattr(g,'program') else 0
b=bytearray(font); k=g0+s+10+2*g.numberOfContours+2+il; b[k:g0+e]=bytes(g0+e-k); open('fonts/caladea_zero.ttf','wb').write(b)
a=ask([('fonts/caladea_zero.ttf','ABC')])[0]; print('zeroed B of Caladea:',a.get('err') or [(x[0],x[1],[len(c[1]) for c in x[4]],str(x[4])[:160]) for x in a['glyphs'][1:2]])
# length
for f,t in [(F+'Caladea-Regular.ttf','Hamburg '),(F+'NotoNaskhArabic-Regular.ttf','سلام '),(F+'NotoSansDevanagari-Regular.ttf','नमस्ते '),(glob.glob('ext/**/NotoNastaliqUrdu-Regular.ttf',recursive=True)[0],'پاکستان زندہ باد '),('/usr/share/fonts/truetype/jetbrains-mono/JetBrainsMono-Regular.ttf','=')]:
    for n in (1,10,100,1000,5000):
        a=ask([(f,t*n)],900)[0]; print(f.split('/')[-1],len(t)*n,'chars',a['ms'],'ms',a.get('err') or len(a['glyphs']),flush=True)
        if a['ms']>20000 or 'Capped' in a.get('err',''): break
