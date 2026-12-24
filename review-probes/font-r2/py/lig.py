from lib import ask
import glob
f='/usr/share/fonts/truetype/jetbrains-mono/JetBrainsMono-Regular.ttf'
f2=glob.glob('ext/**/FiraCode-Light.ttf',recursive=True)[0]
import uharfbuzz as hb
for p,t in[(f,'|||>'),(f2,'||>')]:
    F=hb.Font(hb.Face(hb.Blob.from_file_path(p)));b=hb.Buffer();b.add_str(t);b.guess_segment_properties();hb.shape(F,b)
    x=0
    for i,q in zip(b.glyph_infos,b.glyph_positions):
        e=F.get_glyph_extents(i.codepoint); print(t,i.cluster,F.glyph_to_string(i.codepoint),'cell',x,x+q.x_advance,'ink',e and (x+e.x_bearing,x+e.x_bearing+e.width)); x+=q.x_advance
