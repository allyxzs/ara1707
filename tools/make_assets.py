#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import os, math
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
ACCENT="#f87171"; HERO="hill"; TITLE="ARA 1707 · Cycling Power Lab"; SUB="Power curve · climb hill"
CARDS=[('FTP', '250 W'), ('W / KG', '3.47'), ('CLIMB', '29.1 min')]
def font(s,bold=False):
    p="/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p,s) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def frame(t=0.0):
    W,H=1200,750; img=Image.new("RGB",(W,H),(8,10,18)); d=ImageDraw.Draw(img,"RGBA")
    for y in range(H):
        d.line([(0,y),(W,y)],fill=(int(8+8*y/H),int(10+10*y/H),int(18+16*y/H)))
    d.ellipse([-200,-240,430,330],fill=hx(ACCENT)+(52,))
    d.ellipse([830,430,1380,920],fill=hx(ACCENT)+(36,))
    d.rounded_rectangle([48,36,600,92],28,fill=(255,255,255,18),outline=(255,255,255,45))
    d.text((72,50),TITLE,font=font(26,True),fill=(240,248,255))
    for i,lab in enumerate(["EN","PT","ES"]):
        x=930+i*72; d.rounded_rectangle([x,36,x+60,92],28,fill=hx(ACCENT) if i==0 else (255,255,255,20))
        d.text((x+16,52),lab,font=font(20,True),fill=(10,12,20) if i==0 else (220,240,250))
    d.text((52,118),SUB,font=font(30,True),fill=(245,250,255))
    d.rounded_rectangle([48,180,700,690],32,fill=(255,255,255,14),outline=(255,255,255,50),width=2)
    if HERO=="hill":
        pts=[(90+i*6,640-430/(1+math.exp(-(i-48)/13))) for i in range(98)]
        d.polygon(pts+[(678,660),(90,660)],fill=hx(ACCENT)+(70,))
        d.line(pts,fill=hx(ACCENT),width=7,joint="curve")
        for i in range(6):
            x=100+i*96; h=60+i*52*(0.9+0.1*t)
            d.rounded_rectangle([x,660-h,x+72,660],12,fill=hx(ACCENT)+(150+i*16,))
            d.text((x+18,668-24),f"Z{i+1}",font=font(20,True),fill=(255,255,255))
        cx=90+588*t; cy=640-430/(1+math.exp(-((cx-90)/6-48)/13))
        d.ellipse([cx-17,cy-17,cx+17,cy+17],fill=(255,255,255),outline=hx(ACCENT),width=5)
        d.text((96,214),"POWER CURVE / HILL",font=font(22,True),fill=hx(ACCENT))
    elif HERO=="bike":
        # wheels, frame triangle, angle arc
        for cx in (210,540):
            d.ellipse([cx-105,430,cx+105,640],outline=(230,240,250,220),width=6)
            d.ellipse([cx-10,525,cx+10,545],fill=hx(ACCENT))
        pts=[(210,535),(360,300),(520,330),(540,535),(375,535),(210,535)]
        d.line(pts,fill=hx(ACCENT),width=9,joint="curve")
        d.line([(360,300),(375,535)],fill=(255,255,255,200),width=7)
        d.line([(330,285),(400,285)],fill=(255,255,255),width=9)
        d.line([(500,300),(560,300)],fill=(255,255,255),width=9)
        d.arc([300,455,450,605],start=200,end=330,fill=hx(ACCENT),width=6)
        d.text((330,470),"32°",font=font(34,True),fill=(255,255,255))
        d.text((96,214),"FRAME ANGLES / FIT",font=font(22,True),fill=hx(ACCENT))
        x=120+480*t; d.ellipse([x-12,250,x+12,274],fill=hx(ACCENT))
    else:
        for i in range(5):
            y=250+i*88
            d.rounded_rectangle([90,y,660,y+64],18,fill=(255,255,255,16),outline=hx(ACCENT)+(120,),width=2)
            for x in range(110,650,44):
                d.line([(x,y+32),(x+24,y+32)],fill=hx(ACCENT)+(190,),width=5)
            d.text((104,y+18),str(i+1),font=font(22,True),fill=(255,255,255))
        sx=130+470*t; d.ellipse([sx-20,368,sx+20,408],fill=hx(ACCENT),outline=(255,255,255),width=4)
        d.text((96,214),"POOL LANES / SWOLF",font=font(22,True),fill=hx(ACCENT))
    for i,(lab,val) in enumerate(CARDS):
        y=180+i*132
        d.rounded_rectangle([732,y,1152,y+112],28,fill=(255,255,255,16),outline=(255,255,255,45))
        d.text((762,y+18),lab,font=font(19,True),fill=hx(ACCENT))
        d.text((762,y+48),val,font=font(36,True),fill=(255,255,255))
    return img
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(0.35).save(os.path.join(ROOT,"assets","print.png"))
    frames=[frame(i/11) for i in range(12)]
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
    print("assets ok")
if __name__=="__main__": main()
