#!/usr/bin/env python3
"""Paints the Icon Bar's pictures (crates/eqoa/src/iconbar.png): fifteen of 96 by 96
in a row, in iconbar::ICONS' order. Original art, drawn with cairo; nothing of the
game's is in it. Needs cairocffi (or pycairo), numpy and opencv-python.

    python3 tools/gen_iconbar.py [out.png]
"""
import math, sys
try:
    import cairocffi as cairo
except ImportError:
    import cairo
import numpy as np, cv2
S=256; OUT=96
def rgb(h,a=1.0):
    h=h.lstrip('#'); return tuple(int(h[i:i+2],16)/255 for i in (0,2,4))+(a,)
def lin(x0,y0,x1,y1,*st):
    g=cairo.LinearGradient(x0,y0,x1,y1)
    for t,c in st: g.add_color_stop_rgba(t,*(rgb(c) if isinstance(c,str) else c))
    return g
def rad(cx,cy,r0,r1,*st,fx=None,fy=None):
    g=cairo.RadialGradient(fx if fx is not None else cx,fy if fy is not None else cy,r0,cx,cy,r1)
    for t,c in st: g.add_color_stop_rgba(t,*(rgb(c) if isinstance(c,str) else c))
    return g
INK='#17100a'
class P:
    def __init__(s,bg):
        s.sf=cairo.ImageSurface(cairo.FORMAT_ARGB32,S,S); s.c=cairo.Context(s.sf)
        s.c.set_line_join(cairo.LINE_JOIN_ROUND); s.c.set_line_cap(cairo.LINE_CAP_ROUND)
        a,b=bg
        s.c.rectangle(0,0,S,S); s.c.set_source(rad(120,104,0,190,(0,a),(.55,b),(1,'#070504'))); s.c.fill()
    def path(s,pts,close=True):
        c=s.c; c.new_path()
        for i,p in enumerate(pts):
            if len(p)==2: (c.move_to if i==0 else c.line_to)(*p)
            else: c.curve_to(*p)
        if close: c.close_path()
    def fill(s,src,line=7,ink=INK,keep=False):
        c=s.c
        if isinstance(src,str): c.set_source_rgba(*rgb(src))
        elif isinstance(src,tuple): c.set_source_rgba(*src)
        else: c.set_source(src)
        if line:
            c.fill_preserve(); c.set_line_width(line); c.set_source_rgba(*rgb(ink)); (c.stroke_preserve if keep else c.stroke)()
        else: (c.fill_preserve if keep else c.fill)()
    def stroke(s,col,w,a=1.0):
        c=s.c; c.set_line_width(w)
        if isinstance(col,str): c.set_source_rgba(*rgb(col,a))
        else: c.set_source(col)
        c.stroke()
    def circ(s,x,y,r): s.c.new_path(); s.c.arc(x,y,r,0,2*math.pi)
    def ell(s,x,y,rx,ry,rot=0):
        c=s.c; c.new_path(); c.save(); c.translate(x,y); c.rotate(rot); c.scale(rx,ry); c.arc(0,0,1,0,2*math.pi); c.restore()
    def rrect(s,x,y,w,h,r):
        c=s.c; c.new_path(); c.arc(x+w-r,y+r,r,-math.pi/2,0); c.arc(x+w-r,y+h-r,r,0,math.pi/2); c.arc(x+r,y+h-r,r,math.pi/2,math.pi); c.arc(x+r,y+r,r,math.pi,1.5*math.pi); c.close_path()
    def glow(s,x,y,r,col,a=.8):
        s.circ(x,y,r); s.c.set_source(rad(x,y,0,r,(0,rgb(col,a)),(1,rgb(col,0)))); s.c.fill()
    def shadow(s,x,y,rx,ry,a=.6):
        s.c.save(); s.c.translate(x,y); s.c.scale(1,ry/rx); s.glow(0,0,rx,'#000000',a); s.c.restore()
    def shine(s,x,y,rx,ry,rot,a=.6):
        c=s.c; c.save(); c.translate(x,y); c.rotate(rot); c.scale(rx,ry); c.new_path(); c.arc(0,0,1,0,2*math.pi); c.set_source(rad(0,0,0,1,(0,(1,1,.94,a)),(1,(1,1,.94,0)))); c.fill(); c.restore()
    def out(s,seed):
        b=np.frombuffer(s.sf.get_data(),np.uint8).reshape(S,S,4)[:,:,:3].copy()
        # a painter's grain: broad dabs and fine tooth
        r=np.random.RandomState(seed)
        n=cv2.resize(r.randint(0,255,(64,64),np.uint8),(S,S),interpolation=cv2.INTER_CUBIC)
        m=cv2.resize(r.randint(0,255,(20,20),np.uint8),(S,S),interpolation=cv2.INTER_CUBIC)
        k=0.87+0.16*(n.astype(np.float32)/255)+0.10*(m.astype(np.float32)/255)
        f=np.clip(b.astype(np.float32)*k[:,:,None],0,255).astype(np.uint8)
        f=cv2.bilateralFilter(f,7,28,5)
        f=cv2.resize(f,(OUT,OUT),interpolation=cv2.INTER_AREA)
        bl=cv2.GaussianBlur(f,(0,0),1.1); f=cv2.addWeighted(f,1.45,bl,-0.45,0)
        # inner shade at the rim, where the socket's stone stands over it
        y,x=np.mgrid[0:OUT,0:OUT]; d=np.minimum(np.minimum(x,OUT-1-x),np.minimum(y,OUT-1-y)).astype(np.float32)
        e=np.clip(d/9,0,1)[:,:,None]*0.55+0.45
        return np.clip(f*e,0,255).astype(np.uint8)
GOLD=((0,'#fff0a8'),(.35,'#e8b53c'),(.7,'#b0761c'),(1,'#6a3f0e'))
STEEL=((0,'#f4f7fa'),(.3,'#b4bfca'),(.65,'#6c7884'),(1,'#333c46'))
def coin(p,x,y,r):
    p.ell(x,y,r,r*.92); p.fill(rad(x,y,0,r,*GOLD,fx=x-r*.4,fy=y-r*.45),5)
    p.ell(x,y,r*.62,r*.57); p.stroke('#7a4c10',3.5,.8); p.shine(x-r*.35,y-r*.42,r*.35,r*.2,-.6,.8)

def bags():
    p=P(('#4a5a38','#1c2614')); p.shadow(130,222,104,20)
    p.path([(56,132),(36,158,24,196,46,222),(66,240,190,240,212,222),(234,196,222,158,200,132),(178,112,78,112,56,132)])
    p.fill(rad(120,180,0,130,(0,'#d08d4a'),(.5,'#95552a'),(1,'#472310'),fx=92,fy=150),8)
    p.path([(72,150),(52,176,48,200,60,216)],False); p.stroke('#e9b070',5,.55)
    p.path([(110,144),(104,176,106,206,114,228)],False); p.stroke('#4a2612',4,.7)
    p.path([(156,142),(166,172,166,206,156,228)],False); p.stroke('#4a2612',4,.7)
    p.path([(82,104),(60,82,58,60,72,48),(92,62,106,44,128,50),(150,44,166,62,186,48),(200,60,196,82,176,104)])
    p.fill(lin(70,44,176,110,(0,'#d79a58'),(.6,'#8f5128'),(1,'#4a2512')),8)
    p.path([(100,62),(104,80,104,90,102,102)],False); p.stroke('#4a2612',4,.7)
    p.path([(154,62),(150,80,150,90,152,102)],False); p.stroke('#4a2612',4,.7)
    p.rrect(66,100,126,24,11); p.fill(lin(0,100,0,124,*GOLD),7)
    p.path([(186,112),(214,116,220,140,210,160)],False); p.stroke(INK,13); p.path([(186,112),(214,116,220,140,210,160)],False); p.stroke('#d9a43a',6)
    coin(p,78,208,23); coin(p,120,220,24); coin(p,100,192,20)
    p.shine(96,150,34,14,-.5,.45); return p
def character():
    p=P(('#5a3430','#241010')); p.shadow(128,226,90,18)
    p.path([(128,16),(150,24,196,32,206,62),(182,56,162,60,146,72),(110,72)]); p.fill(lin(120,16,206,70,(0,'#ef5a40'),(.6,'#a81f18'),(1,'#540a0a')),7)
    p.path([(52,140),(48,76,84,46,128,44),(172,46,208,76,204,140),(204,190,186,212,170,226),(160,206,150,190,150,166),(106,166),(106,190,96,206,86,226),(70,212,52,190,52,140)])
    p.fill(lin(60,50,200,220,*STEEL),8)
    p.path([(62,120),(64,84,88,62,118,58)],False); p.stroke('#ffffff',7,.7)
    p.path([(66,134),(106,132,116,140,122,152),(110,162,86,164,70,156)]); p.fill('#0c0a0c',6)
    p.path([(190,134),(150,132,140,140,134,152),(146,162,170,164,186,156)]); p.fill('#0c0a0c',6)
    p.path([(118,46),(138,46),(140,150),(146,196),(128,210),(110,196),(116,150)]); p.fill(lin(108,0,148,0,(0,'#fff0a8'),(.45,'#e2ad38'),(1,'#7a4a10')),7)
    p.path([(52,124),(90,116,166,116,204,124),(204,136),(166,128,90,128,52,136)]); p.fill(lin(50,0,206,0,(0,'#f7d873'),(.5,'#d39c2c'),(1,'#7a4a10')),6)
    for x,y in ((66,178),(190,178),(76,200),(180,200)): p.circ(x,y,5); p.fill('#e9c55a',4)
    p.shine(92,88,28,16,-.7,.75); return p
def abilities():
    p=P(('#38427c','#12142e')); p.shadow(128,218,112,20); p.glow(128,96,120,'#6aa8ff',.6)
    p.path([(18,86),(18,208),(60,196,100,200,128,220),(156,200,196,196,238,208),(238,86),(196,74,156,80,128,100),(100,80,60,74,18,86)])
    p.fill(lin(0,80,0,220,(0,'#7c3a9a'),(1,'#341046')),8)
    p.path([(30,76),(66,64,102,70,128,92),(128,206),(102,186,66,182,30,194)]); p.fill(lin(30,0,128,0,(0,'#fff6da'),(.7,'#e6d2a2'),(1,'#a4875a')),6)
    p.path([(226,76),(190,64,154,70,128,92),(128,206),(154,186,190,182,226,194)]); p.fill(lin(128,0,226,0,(0,'#a4875a'),(.3,'#e6d2a2'),(1,'#fff6da')),6)
    for i in range(5):
        y=100+i*17
        p.path([(44,y-4),(66,y-9,90,y-6,112,y+5)],False); p.stroke('#7a5a34',5,.65)
        if i!=1 and i!=2: p.path([(212,y-4),(190,y-9,166,y-6,144,y+5)],False); p.stroke('#7a5a34',5,.65)
    p.circ(178,124,20); p.stroke('#a8301c',5,.8); p.path([(178,106),(192,134),(164,134)]); p.stroke('#a8301c',4,.8)
    # the spark that stands over it
    p.glow(128,62,64,'#bfe6ff',.95)
    pts=[]
    for i in range(16):
        r=(50 if i%4==0 else 25 if i%4==2 else 12); a=-math.pi/2+i*math.pi/8; pts.append((128+r*math.cos(a),62+r*math.sin(a)))
    p.path(pts); p.fill(rad(128,62,0,50,(0,'#ffffff'),(.4,'#c4ecff'),(1,'#3c8cf0')),5,ink='#14306c'); p.circ(128,62,8); p.fill('#ffffff',0); return p
def quests():
    p=P(('#6c4a26','#2a1808')); p.shadow(130,226,96,18)
    p.path([(66,44),(196,44),(190,80,198,130,192,212),(62,212),(70,150,60,90,66,44)]); p.fill(lin(60,40,200,214,(0,'#fff2cc'),(.55,'#e8cd92'),(1,'#a87c42')),8)
    for i in range(5):
        y=86+i*22; p.path([(88,y),(110,y-3,140,y+3,(172 if i%2==0 else 154),y)],False); p.stroke('#6a4422',6.5,.8)
    for y,rot in ((40,0),(214,0)):
        p.rrect(44,y-16,170,32,16); p.fill(lin(0,y-16,0,y+16,(0,'#fff0c4'),(.5,'#d8b474'),(1,'#7c5426')),8)
        for x in (44,214):
            p.ell(x,y,10,16); p.fill(rad(x,y,0,16,(0,'#8a5a2a'),(1,'#d8b474')),6)
    p.path([(150,190),(140,244),(158,232),(168,248),(176,190)]); p.fill(lin(0,190,0,248,(0,'#d02a20'),(1,'#6a0c0c')),6)
    p.circ(164,182,27); p.fill(rad(164,182,0,27,(0,'#ff7a5a'),(.5,'#c8241c'),(1,'#5e0a0a'),fx=154,fy=170),7); p.circ(164,182,16); p.stroke('#ff9a7a',4,.7); p.shine(154,170,10,6,-.6,.8); return p
def bust(p,x,y,k,hair,skin,cloth):
    p.path([(x-52*k,y+92*k),(x-50*k,y+48*k,x-26*k,y+36*k,x,y+36*k),(x+26*k,y+36*k,x+50*k,y+48*k,x+52*k,y+92*k)]); p.fill(lin(x-50*k,y+30*k,x+50*k,y+92*k,*cloth),8)
    p.path([(x-14*k,y+20*k),(x-14*k,y+46*k),(x,y+58*k),(x+14*k,y+46*k),(x+14*k,y+20*k)]); p.fill(skin[2],5)
    p.ell(x,y,27*k,32*k); p.fill(rad(x,y,0,34*k,(0,skin[0]),(.6,skin[1]),(1,skin[2]),fx=x-10*k,fy=y-10*k),7)
    p.path([(x-30*k,y+8*k),(x-38*k,y-34*k,x-12*k,y-46*k,x+4*k,y-42*k),(x+34*k,y-42*k,x+36*k,y-10*k,x+30*k,y+10*k),(x+26*k,y-8*k,x+16*k,y-18*k,x+2*k,y-16*k),(x-14*k,y-16*k,x-24*k,y-8*k,x-30*k,y+8*k)]); p.fill(lin(x-30*k,y-44*k,x+30*k,y+8*k,*hair),6)
    p.circ(x-10*k,y+3*k,3.6*k); p.fill('#20130c',0); p.circ(x+10*k,y+3*k,3.6*k); p.fill('#20130c',0); p.path([(x-9*k,y+17*k),(x-3*k,y+22*k,x+3*k,y+22*k,x+9*k,y+17*k)],False); p.stroke('#7a3a24',3.6*k,.9)
def friends():
    p=P(('#3c6a4a','#10261a')); p.shadow(128,232,110,18)
    bust(p,170,92,1.05,((0,'#5a3a22'),(1,'#1e0f08')),('#ffd8ac','#dc9f6c','#8e5532'),((0,'#d8554a'),(.6,'#8c1f1c'),(1,'#400a0a')))
    bust(p,92,118,1.22,((0,'#ffe08a'),(1,'#a06a1c')),('#ffe4c0','#eab382','#9c6440'),((0,'#6aa0e8'),(.6,'#2c5aa8'),(1,'#10244e')))
    p.path([(54,206),(72,184,112,184,130,206)],False); p.stroke('#ffe39a',5,.8); return p
def guild():
    p=P(('#4a3a68','#1a1028')); p.shadow(128,232,84,14)
    p.rrect(40,26,176,15,7); p.fill(lin(0,26,0,41,(0,'#e0b060'),(1,'#5a3410')),6)
    for x in (40,216): p.circ(x,33,13); p.fill(rad(x,33,0,13,*GOLD,fx=x-4,fy=28),6)
    p.path([(60,42),(196,42),(196,190),(128,232),(60,190)]); p.fill(lin(60,40,196,220,(0,'#4a8ae0'),(.5,'#1f4fa4'),(1,'#0c1f4c')),8)
    p.path([(74,46),(182,46),(182,182),(128,215),(74,182)]); p.stroke('#f0c552',6,.95)
    p.path([(100,46),(96,100,102,150,98,192)],False); p.stroke('#0c1f4c',7,.35); p.path([(156,46),(162,100,154,150,160,190)],False); p.stroke('#8cc0ff',6,.28)
    # a crown over a tower
    p.path([(92,98),(84,62),(108,80),(128,54),(148,80),(172,62),(164,98)]); p.fill(lin(84,54,172,100,*GOLD),6)
    for x,y in ((84,62),(128,54),(172,62)): p.circ(x,y,6); p.fill('#ff6a50',4)
    p.path([(100,176),(100,118),(112,118),(112,128),(122,128),(122,118),(134,118),(134,128),(144,128),(144,118),(156,118),(156,176)]); p.fill(lin(100,0,156,0,(0,'#fff0b0'),(.6,'#d8a236'),(1,'#7a4a10')),6)
    p.path([(119,176),(119,158),(119,146,137,146,137,158),(137,176)]); p.fill('#1a0f06',4); return p
def group():
    p=P(('#2e6070','#0c1e26')); p.shadow(120,224,96,18)
    p.path([(160,160),(178,146),(230,206),(226,228),(208,230),(156,176)]); p.fill(lin(160,150,226,228,(0,'#d08d4a'),(.5,'#8a4a20'),(1,'#3a1a0a')),8)
    p.path([(172,166),(214,214)],False); p.stroke('#ffcf90',5,.6)
    p.circ(108,104,78); p.fill(rad(108,104,0,78,(0,'#d6f2ff'),(.6,'#7ab8d8'),(1,'#2c6a90'),fx=84,fy=74),0)
    p.c.save(); p.circ(108,104,64); p.c.clip()
    bust(p,62,116,.62,((0,'#ffe08a'),(1,'#a06a1c')),('#ffe4c0','#eab382','#9c6440'),((0,'#58b060'),(1,'#174a20')))
    bust(p,154,116,.62,((0,'#3a2a22'),(1,'#120a08')),('#e8b88a','#b87c4e','#6a4024'),((0,'#b070d8'),(1,'#421a60')))
    bust(p,108,100,.86,((0,'#a05a2a'),(1,'#3c1a0a')),('#ffd8ac','#dc9f6c','#8e5532'),((0,'#d8554a'),(1,'#5a1010')))
    p.c.restore()
    p.circ(108,104,71); p.stroke(INK,24); p.circ(108,104,71); p.stroke(lin(40,36,176,172,*GOLD),15)
    p.path([(56,80),(66,54,84,46,104,44)],False); p.stroke('#ffffff',8,.7); return p
def auction():
    p=P(('#6a3a2a','#261008')); p.shadow(128,228,108,18)
    p.path([(44,196),(212,196),(222,226),(34,226)]); p.fill(lin(0,196,0,226,(0,'#b8713a'),(1,'#4a2210')),8)
    p.ell(128,192,74,17); p.fill(lin(54,176,202,208,(0,'#e8a45e'),(.6,'#a05a2a'),(1,'#5a2c12')),7)
    c=p.c; c.save(); c.translate(122,110); c.rotate(-.62)
    p.rrect(-6,-10,126,21,10); p.fill(lin(0,-10,0,11,(0,'#e2a05a'),(.5,'#9a5528'),(1,'#44200e')),7)
    p.rrect(-58,-58,60,112,12); p.fill(lin(-58,0,2,0,(0,'#d88f4a'),(.35,'#f0b472'),(1,'#5e2e14')),8)
    for y in (-46,30): p.rrect(-63,y,70,15,6); p.fill(lin(-60,0,6,0,*((0,'#fff0a8'),(.5,'#e0a834'),(1,'#7a4a10'))),6)
    c.restore()
    coin(p,186,196,21); coin(p,210,208,20); coin(p,196,178,18)
    p.shine(84,96,22,9,-.62,.6); return p
def mapp():
    p=P(('#2f5c58','#0e2220')); p.shadow(128,220,112,18)
    top=[(22,56),(92,36),(164,60),(234,38)]; bot=[(234,190),(164,214),(92,190),(22,210)]
    cols=(('#fff0c6','#dcbc7e'),('#d9b678','#b08a4c'),('#fff0c6','#dcbc7e'))
    for i in range(3):
        a,b=top[i],top[i+1]; d,e=bot[2-i],bot[3-i]
        p.path([a,b,d,e]); p.fill(lin(a[0],a[1],b[0],d[1],(0,cols[i][0]),(1,cols[i][1])),7)
    p.path([(24,120),(50,104,60,134,90,122)],False); p.stroke('#3d86b8',11,.85)
    p.path([(168,176),(184,160,206,176,230,158)],False); p.stroke('#3d86b8',11,.85)
    for x,y in ((40,82),(58,74),(48,92)): p.path([(x-12,y+12),(x,y-12),(x+12,y+12)]); p.fill('#5a8a3c',4)
    p.c.set_dash([13,12]); p.path([(48,176),(80,150,110,170,128,136),(142,112,160,120,186,98)],False); p.stroke('#8a2a18',8); p.c.set_dash([])
    p.path([(176,76),(206,108)],False); p.stroke('#d02a1c',14); p.path([(206,76),(176,108)],False); p.stroke('#d02a1c',14)
    # the compass laid on it
    p.circ(124,176,38); p.fill(rad(124,176,0,38,(0,'#fff8e0'),(.7,'#e4cc94'),(1,'#a07c40')),0); p.circ(124,176,36); p.stroke(INK,16); p.circ(124,176,36); p.stroke(lin(90,140,160,212,*GOLD),9)
    p.path([(140,150),(132,182),(116,170)]); p.fill('#d8301f',4); p.path([(108,202),(116,170),(132,182)]); p.fill('#38485a',4); return p
def star(x,y,r,q,n=5,o=-math.pi/2): return [(x+(r if i%2==0 else q)*math.cos(o+i*math.pi/n),y+(r if i%2==0 else q)*math.sin(o+i*math.pi/n)) for i in range(2*n)]
def mastery():
    p=P(('#6a2f5c','#240c20')); p.shadow(128,232,80,14)
    for s in (-1,1):
        p.path([(128+s*16,150),(128+s*64,140),(128+s*78,232),(128+s*48,216),(128+s*30,240)]); p.fill(lin(128,140,128+s*70,236,(0,'#e84a3a'),(.6,'#9c1a18'),(1,'#460808')),7)
    pts=[]
    for i in range(32):
        r=92 if i%2==0 else 80; a=i*math.pi/16; pts.append((128+r*math.cos(a),104+r*math.sin(a)))
    p.path(pts); p.fill(lin(50,20,206,190,*GOLD),8)
    p.circ(128,104,66); p.fill(rad(128,104,0,66,(0,'#6a9af0'),(.6,'#2a4cb0'),(1,'#0c1a50'),fx=108,fy=78),7)
    p.path(star(128,106,56,24)); p.fill(rad(128,106,0,56,(0,'#fffbe0'),(.5,'#ffd64e'),(1,'#c07c14'),fx=114,fy=86),6)
    q=star(128,106,56,24)
    for i in range(0,10,2): p.path([(128,106),q[i],q[(i+1)%10]]); p.fill((.45,.22,0,.32),0)
    p.shine(88,54,30,12,-.7,.75); return p
def factions():
    p=P(('#4e5a66','#161c22')); p.shadow(128,232,80,14)
    def flag(s,cols):
        c=p.c; c.save(); c.translate(128,150); c.scale(s,1); c.rotate(.46)
        p.rrect(-6,-132,12,218,6); p.fill(lin(-6,0,6,0,(0,'#e8b06a'),(1,'#5a3010')),6)
        p.path([(0,-164),(13,-138),(0,-122),(-13,-138)]); p.fill(lin(-12,0,12,0,*STEEL),6)
        p.path([(6,-118),(36,-132,58,-98,92,-112),(88,-88,92,-70,96,-46),(62,-34,40,-66,6,-50)]); p.fill(lin(6,-120,96,-40,*cols),7)
        p.path([(20,-106),(26,-86,24,-74,22,-62)],False); p.stroke('#ffffff',5,.35); p.circ(52,-82,13); p.fill(rad(52,-82,0,13,*GOLD,fx=47,fy=-88),5); c.restore()
    flag(1,((0,'#6ab0ff'),(.5,'#2358b8'),(1,'#0a1c50'))); flag(-1,((0,'#ff7a5c'),(.5,'#b8241c'),(1,'#500a0a')))
    p.path([(128,120),(160,132,172,132),(172,176,154,202,128,216),(102,202,84,176,84,132),(98,132,114,128,128,120)]) if False else None
    p.path([(128,116),(142,126,158,130,172,130),(172,176,154,204,128,220),(102,204,84,176,84,130),(98,130,114,126,128,116)]); p.fill(lin(84,116,172,220,*STEEL),8)
    p.path([(128,132),(140,140,150,142,158,142),(158,172,146,192,128,204),(110,192,98,172,98,142),(106,142,116,140,128,132)]); p.fill(lin(98,132,158,204,(0,'#fff0a8'),(.5,'#d8a236'),(1,'#7a4a10')),5); p.path([(128,134),(128,202)],False); p.stroke('#5a3410',5,.6); return p
def gear(p,x,y,r,n,st,hole,rot=0):
    pts=[]
    for i in range(n):
        a=rot+i*2*math.pi/n; w=math.pi/n
        for t,q in ((-.62,.78),(-.40,1),(.40,1),(.62,.78)): pts.append((x+r*q*math.cos(a+t*w),y+r*q*math.sin(a+t*w)))
    p.path(pts); p.fill(lin(x-r,y-r,x+r,y+r,*st),8)
    p.circ(x,y,r*.60); p.stroke('#ffffff',4,.28); p.circ(x,y,r*.56); p.stroke(INK,4,.55)
    p.circ(x,y,r*hole); p.fill('#0e0a08',7); p.path([(x-r*.7,y-r*.35),(x-r*.55,y-r*.62,x-r*.3,y-r*.76,x-r*.05,y-r*.78)],False); p.stroke('#ffffff',6,.55)
def settings():
    p=P(('#5c5140','#1e180e')); p.shadow(128,232,100,16)
    gear(p,176,172,62,9,STEEL,.30,.2); gear(p,98,100,82,10,GOLD,.30,.1); return p
def quick():
    p=P(('#17434a','#0c2329')); p.shadow(128,214,86,14)
    c=p.c; c.new_path(); x,y,w,h,r=30,40,196,140,38; pi=3.14159265
    c.arc(x+w-r,y+r,r,-pi/2,0); c.arc(x+w-r,y+h-r,r,0,pi/2); c.line_to(116,y+h); c.line_to(66,222); c.line_to(76,y+h)
    c.arc(x+r,y+h-r,r,pi/2,pi); c.arc(x+r,y+r,r,pi,1.5*pi); c.close_path()
    p.fill(lin(60,36,190,190,(0,'#fdf6dc'),(.5,'#e6d2a0'),(1,'#a98a55')),9); p.shine(84,64,46,13,-.12,.75); p.glow(130,114,92,'#ffb020',.55)
    p.path([(152,14),(74,122),(121,126),(96,212),(188,92),(138,90)]); p.fill(lin(100,14,150,212,(0,'#fff6b8'),(.35,'#ffd23e'),(.7,'#ee9a14'),(1,'#a8560a')),10)
    p.path([(143,34),(90,115),(110,116)]); p.c.set_source_rgba(1,1,.9,.6); p.c.fill(); return p
def craft():
    p=P(('#7a3216','#260c06')); p.shadow(128,236,100,14); p.glow(120,120,110,'#ff8a2a',.55)
    # the anvil, and the iron hot on it
    p.path([(70,236),(70,222),(88,212,98,204,100,188),(156,188),(158,204,168,212,186,222),(186,236)]); p.fill(lin(70,186,186,236,(0,'#8d98a4'),(.6,'#4c555f'),(1,'#1e242a')),8)
    p.path([(18,142),(54,142),(54,136),(226,136),(226,160),(206,166,190,174,180,190),(92,190),(86,172,44,170,18,142)]); p.fill(lin(18,134,226,192,*STEEL),8)
    p.path([(62,143),(216,143)],False); p.stroke('#ffffff',5,.75)
    p.rrect(74,116,92,20,6); p.fill(lin(74,0,166,0,(0,'#b8240c'),(.45,'#ffb030'),(.6,'#fff0a0'),(1,'#d8400c')),7)
    p.glow(122,122,46,'#ffd060',.75)
    # the hammer over it
    c=p.c; c.save(); c.translate(150,72); c.rotate(.42)
    p.rrect(4,-9,104,19,9); p.fill(lin(0,-9,0,10,(0,'#e2a05a'),(.5,'#9a5528'),(1,'#44200e')),7)
    p.rrect(-34,-44,46,88,9); p.fill(lin(-34,0,12,0,(0,'#f4f7fa'),(.35,'#aab4be'),(1,'#3c454e')),8)
    for y in (-50,34): p.rrect(-39,y,56,16,5); p.fill(lin(-38,0,16,0,(0,'#fff0a8'),(.5,'#e0a834'),(1,'#7a4a10')),6)
    c.restore()
    for x,y,r,g in ((70,98,17,7),(44,118,12,5),(94,72,12,5),(50,80,8,3),(178,112,11,4)): p.glow(x,y,r*1.6,'#ffc040',.8); p.path(star(x,y,r,g*.6,4)); p.fill('#fff4b0',3,ink='#c05a0c')
    return p
def menu():
    p=P(('#34506a','#0e1a26')); p.shadow(128,232,96,16)
    p.path([(44,54),(44,30,70,22,128,22),(186,22,212,30,212,54),(212,214),(204,226),(52,226),(44,214)]); p.fill(lin(44,20,212,226,(0,'#c8c6bc'),(.45,'#8a8980'),(1,'#403f3a')),9)
    p.path([(60,62),(60,46,80,38,128,38),(176,38,196,46,196,62),(196,206),(60,206)]); p.fill(lin(60,38,196,206,(0,'#5a5850'),(1,'#34332e')),5)
    p.path([(66,196),(66,64),(66,50,86,44,128,44)],False); p.stroke('#000000',5,.5)
    for i,g in enumerate((((0,'#ff9a80'),(.5,'#cc2418'),(1,'#500a08')),((0,'#a8dcff'),(.5,'#2878d8'),(1,'#0a2458')),((0,'#b8f0a0'),(.5,'#38a03c'),(1,'#0c4412')))):
        y=82+i*46
        p.path([(84,y-15),(99,y),(84,y+15),(69,y)]); p.fill(lin(70,y-14,98,y+14,*g),5); p.shine(80,y-5,5,3,-.6,.9)
        p.rrect(112,y-8,72,16,7); p.fill(lin(0,y-8,0,y+8,(0,'#ffe9a0'),(.5,'#d8a236'),(1,'#7a4a10')),5)
    p.path([(56,40),(90,28,140,26,190,34)],False); p.stroke('#ffffff',5,.5); return p
ALL=[('bags',bags),('character',character),('abilities',abilities),('quick',quick),('mastery',mastery),('quests',quests),('map',mapp),('factions',factions),('friends',friends),('guild',guild),('group',group),('auction',auction),('craft',craft),('settings',settings),('menu',menu)]
if __name__ == '__main__':
    out = sys.argv[1] if len(sys.argv) > 1 else 'crates/eqoa/src/iconbar.png'
    cv2.imwrite(out, np.hstack([f().out(i + 3) for i, (_, f) in enumerate(ALL)]))
