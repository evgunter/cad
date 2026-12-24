import sys,glob,collections
from lib import ask
import uharfbuzz as hb
from fontTools import unicodedata as US
print('harfbuzz',hb.version_string())
TEXTS=["R2","PN-4471 REV B","AVATAR To We","office affluent fjord first","Ø12.5 ±0.1","M6×1 -> == != <= >= www ***","Größe ñandú","e\u0301cole q\u0323\u0301","Ёлка ГОСТ","Ωμέγα","abc Ωμ Где","سلام","بِسْمِ اللَّهِ","یہ ایک جملہ ہے","(سلام)","שלום","שָׁלוֹם","नमस्ते कि क्ष र्क","বাংলা ক্ষ","ਪੰਜਾਬੀ","ગુજરાતી","தமிழ் கொ","తెలుగు","ಕನ್ನಡ","മലയാളം","සිංහල","ไทยนี้","ខ្មែរ","မြန်မာ","བོད་ཡིག","漢字かなカナ","한국어","ᄒᆞᆫ","ܫܠܡܐ","1⁄2 ﬁ x\u200dy a\u00adb","a\u2009b\u2011c","{[<|>]} |> <- <=> ==="]
fonts=[f for f in sorted(set([x for x in glob.glob('ext/**/*.[ot]tf',recursive=True) if 'noto' not in x or 'Regular' in x][::2]+glob.glob('/usr/share/fonts/**/*.[ot]tf',recursive=True)[::2]+glob.glob('/root/.local/share/cad-work/review-font-r2/cad/crates/text-outlines/tests/fonts/*.?tf'))) ]
def runs(t):
    # independent script itemisation by hb's own unicode funcs
    out=[]
    for i,c in enumerate(t):
        s=US.script(c); s=None if s in('Zyyy','Zinh','Zzzz') else s
        if out and (s is None or out[-1][0] is None or out[-1][0]==s):
            out[-1][0]=out[-1][0] or s; out[-1][2]=i+1
        else: out.append([s,i,i+1])
    return out
RTL={'Arab','Hebr','Syrc'}
def norm(cs):
    o=[]
    for st,ss in cs:
        at=st;k=[]
        for x in ss:
            if any(abs(a-b)>1e-3 for p in x for a,b in zip(p,at)): k.append(x)
            at=x[-1]
        if k:
            pcs=[];at=st
            for x in k: pcs.append([at]+x); at=x[-1]
            i=min(range(len(pcs)),key=lambda i:[round(v,2) for p in pcs[i] for v in p])
            pcs=pcs[i:]+pcs[:i]; o.append([pcs[0][0],[q[1:] for q in pcs]])
    return o
tot=collections.Counter(); bad=collections.Counter()
for fp in fonts:
    blob=hb.Blob.from_file_path(fp); face=hb.Face(blob); font=hb.Font(face)
    ans=ask([(fp,t) for t in TEXTS])
    for t,a in zip(TEXTS,ans):
        rs=runs(t); rtl=any(r[0] in RTL for r in rs)
        G=[]; x=y=0
        byte=[len(t[:i].encode()) for i in range(len(t)+1)]
        for s,i,j in (reversed(rs) if rtl else rs):
            b=hb.Buffer(); b.add_codepoints([ord(c) for c in t],i,j-i) if False else None
            for k in range(i,j): b.add_utf8(t[k].encode()) if False else None
            b.add_str(t[i:j]); 
            if s: b.script=s
            b.direction='rtl' if rtl else 'ltr'
            if not s: b.script='Zyyy'
            hb.shape(font,b)
            for inf,p in zip(b.glyph_infos,b.glyph_positions):
                G.append((inf.codepoint,byte[i+inf.cluster],x+p.x_offset,y+p.y_offset,p.x_advance,p.y_advance)); x+=p.x_advance;y+=p.y_advance
        def paths(g):
            P=[]
            df=hb.DrawFuncs()
            df.set_move_to_func(lambda x,y,d:P.append([[x,y],[]]))
            df.set_line_to_func(lambda x,y,d:P[-1][1].append([[x,y]]))
            df.set_quadratic_to_func(lambda a,b,x,y,d:P[-1][1].append([[a,b],[x,y]]))
            df.set_cubic_to_func(lambda a,b,c,e,x,y,d:P[-1][1].append([[a,b],[c,e],[x,y]]))
            df.set_close_path_func(lambda d:None)
            font.draw_glyph(g,df)
            for c in P:
                if c[1] and c[1][-1][-1]!=c[0]: c[1].append([c[0]])
            return [c for c in P if c[1] and not (len(c[1])==1 and c[1][0]==[c[0]])]
        if 'err' in a:
            z=[g for g in G if g[0]==0]
            k=a['err'].split(' ')[0].split('(')[0]
            if k=='NoCharacter' and z: tot['refused ok']+=1
            else: tot['refused '+k]+=1; print('REF',fp.split('/')[-1],ascii(t),a['err'],'hb0' if z else '')
            continue
        A=[(g[0],g[1][0],g[2][0],g[2][1],g[3][0],g[3][1]) for g in a['glyphs']]
        if A==G:
            okp=True
            for g in a['glyphs']:
                p=norm(paths(g[0])); q=norm(g[4])
                if len(p)!=len(q) or any(abs(u-v)>0.002 for c,d in zip(p,q) for u,v in zip([*c[0],*[n for s in c[1] for pt in s for n in pt]],[*d[0],*[n for s in d[1] for pt in s for n in pt]])) or [len(s) for c in p for s in c[1]]!=[len(s) for c in q for s in c[1]]:
                    okp=False; print('OUTLINE',fp.split('/')[-1],ascii(t),g[0],len(p),len(q),[(c,d) for c,d in zip(p,q) if c!=d][:1].__str__()[:1500]); break
            tot['same' if okp else 'outline differs']+=1
        else:
            tot['DIFF']+=1
            d=[(u,v) for u,v in zip(A,G) if u!=v][:2]
            print('DIFF',fp.split('/')[-1],ascii(t),len(A),len(G),d)
print(tot)
