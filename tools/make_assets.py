#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL). Deterministic, offline."""
import json, math, os
from PIL import Image, ImageDraw, ImageFont

PALETTE = "#38bdf8"; ACCENT2 = "#34d399"; HERO = "vials"
TITLE = "ARA 1631 — Water Quality Lab"; SLOGAN = "pH, turbidity and oxygen — sample vials scored against safe ranges."
ROWS = json.loads("""[{"name": "Tap sample", "score": 90.7}, {"name": "River upstream", "score": 83.0}, {"name": "Pond", "score": 53.6}, {"name": "Rain barrel", "score": 81.2}, {"name": "Well", "score": 84.4}]""")
HERE = os.path.dirname(os.path.abspath(__file__)); ASSETS = os.path.join(HERE, "..", "assets")

def font(size, bold=False):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        if os.path.exists(p): return ImageFont.truetype(p, size)
    return ImageFont.load_default()

def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
P, Q = hx(PALETTE), hx(ACCENT2); BG=(7,11,20); CARD=(16,24,42); TXT=(238,242,255); MUT=(159,176,216)

def hero(d, x, y, s):
    if HERO=="silhouette":
        d.ellipse([x+s*.38,y,x+s*.62,y+s*.24],outline=P,width=6)
        d.line([x+s*.5,y+s*.26,x+s*.5,y+s*.62],fill=P,width=16)
        d.line([x+s*.28,y+s*.4,x+s*.72,y+s*.4],fill=P,width=13)
        d.line([x+s*.5,y+s*.62,x+s*.36,y+s*.96],fill=P,width=13)
        d.line([x+s*.5,y+s*.62,x+s*.64,y+s*.96],fill=P,width=13)
        d.ellipse([x+s*.44,y+s*.36,x+s*.56,y+s*.5],fill=Q)
    elif HERO=="brain":
        for i,(cx,cy,r) in enumerate([(.34,.4,.24),(.6,.34,.27),(.45,.62,.26),(.7,.6,.2),(.24,.66,.17)]):
            d.ellipse([x+s*(cx-r),y+s*(cy-r*.72),x+s*(cx+r),y+s*(cy+r*.72)],outline=P if i%2==0 else Q,width=6)
    elif HERO=="petri":
        d.ellipse([x+s*.06,y+s*.06,x+s*.94,y+s*.94],outline=P,width=7)
        for i,(cx,cy,r) in enumerate([(.34,.34,.07),(.58,.27,.05),(.69,.5,.085),(.4,.62,.06),(.6,.72,.045),(.27,.5,.04)]):
            d.ellipse([x+s*(cx-r),y+s*(cy-r),x+s*(cx+r),y+s*(cy+r)],fill=P if i%3 else Q)
    elif HERO in ("dial","dials"):
        dials=[(.5,.5,.42)] if HERO=="dial" else [(.32,.38,.26),(.72,.32,.2),(.52,.74,.23)]
        for i,(cx,cy,r) in enumerate(dials):
            d.ellipse([x+s*(cx-r),y+s*(cy-r),x+s*(cx+r),y+s*(cy+r)],outline=P if i!=1 else Q,width=6)
            a=math.radians(-50+i*60); d.line([x+s*cx,y+s*cy,x+s*cx+s*(r-.06)*math.cos(a),y+s*cy+s*(r-.06)*math.sin(a)],fill=Q if i!=1 else P,width=7)
            d.ellipse([x+s*cx-9,y+s*cy-9,x+s*cx+9,y+s*cy+9],fill=P)
    elif HERO=="ruler":
        d.rounded_rectangle([x+s*.7,y+s*.04,x+s*.9,y+s*.96],radius=12,outline=P,width=5)
        for i in range(11): d.line([x+s*.72,y+s*(.08+i*.085),x+s*(.87 if i%2==0 else .81),y+s*(.08+i*.085)],fill=Q,width=4)
        d.line([x+s*.36,y+s*.96,x+s*.36,y+s*.45],fill=P,width=10)
        d.ellipse([x+s*.1,y+s*.3,x+s*.38,y+s*.58],fill=P); d.ellipse([x+s*.34,y+s*.18,x+s*.62,y+s*.46],fill=Q)
        d.line([x+s*.12,y+s*.96,x+s*.62,y+s*.96],fill=Q,width=7)
    elif HERO=="layers":
        cols=[P,(217,119,6),(146,64,14),(87,83,78),Q]
        for i,c in enumerate(cols):
            d.rounded_rectangle([x+s*.06,y+s*(.1+i*.17),x+s*.94,y+s*(.24+i*.17)],radius=16,fill=c)
    else: # vials
        for i,h in enumerate([.5,.68,.32,.58,.43]):
            vx=x+s*(.08+i*.18)
            d.rounded_rectangle([vx,y+s*.22,vx+s*.13,y+s*.94],radius=14,outline=Q,width=4)
            d.rounded_rectangle([vx+5,y+s*(.94-h),vx+s*.13-5,y+s*.92],radius=10,fill=P)
            d.rounded_rectangle([vx+s*.03,y+s*.12,vx+s*.1,y+s*.22],radius=5,fill=Q)

def frame(W,H,prog):
    img=Image.new("RGB",(W,H),BG); d=ImageDraw.Draw(img)
    d.ellipse([-W*.25,-H*.55,W*.45,H*.25],fill=tuple(int(c*.16) for c in P))
    d.ellipse([W*.72,-H*.5,W*1.25,H*.3],fill=tuple(int(c*.14) for c in Q))
    d.text((48,38),TITLE,font=font(40,True),fill=TXT)
    d.text((50,92),SLOGAN[:72],font=font(20),fill=MUT)
    d.rounded_rectangle([48,140,430,140+430],radius=28,fill=CARD,outline=(255,255,255))
    hero(d,78,160,370)
    mx=max(abs(r["score"]) for r in ROWS) or 1
    for i,r in enumerate(ROWS):
        cy=150+i*86
        d.rounded_rectangle([470,cy,W-48,cy+72],radius=20,fill=CARD)
        d.text((494,cy+10),r["name"],font=font(22,True),fill=TXT)
        bw=int((W-760)*abs(r["score"])/mx*prog)
        d.rounded_rectangle([494,cy+44,494+max(10,bw),cy+60],radius=8,fill=P if i%2==0 else Q)
        d.text((W-190,cy+14),f"{r['score']:.2f}",font=font(26,True),fill=P)
    d.text((50,H-44),"EN · PT · ES   127.0.0.1:16310",font=font(19,True),fill=P)
    return img

os.makedirs(ASSETS,exist_ok=True)
frame(1200,750,1.0).save(os.path.join(ASSETS,"print.png"))
frames=[frame(900,560,(i+1)/12) for i in range(12)]
frames[0].save(os.path.join(ASSETS,"demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
print("assets ok")
