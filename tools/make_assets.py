#!/usr/bin/env python3
"""Generate print.png + demo.gif with PIL, reflecting the real dark UI."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(__file__), "..")
ACCENT = "#f59e0b"; BG = (18, 10, 2); TITLE = "Energy Transition Scenario Planner"; SUB = "Energy mix ribbons for the road beyond fossil."
BIG = "90% clean"; BIGLBL = "clean share"; KIND = "ribbons"
def font(sz, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf" % ("-Bold" if bold else "")
    try: return ImageFont.truetype(p, sz)
    except Exception: return ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2], 16) for i in (1, 3, 5))
def frame(w, h, t):
    img = Image.new("RGB", (w, h), BG); d = ImageDraw.Draw(img, "RGBA")
    ac = hx(ACCENT)
    for i in range(28):
        r = 60 + i * 22
        d.ellipse([-r + w * 0.12, -r, r + w * 0.12, r], fill=ac + (max(0, 26 - i),))
    d.rounded_rectangle([36, 30, 215, 74], 22, fill=(255, 255, 255, 22), outline=(255, 255, 255, 60))
    d.text((58, 42), "ARA 2059", font=font(22, True), fill=(248, 250, 252))
    for j, lab in enumerate(["EN", "PT", "ES"]):
        x = w - 250 + j * 72
        d.rounded_rectangle([x, 30, x + 60, 74], 22, fill=ac + (255,) if j == 0 else (255, 255, 255, 22))
        d.text((x + 16, 42), lab, font=font(20, True), fill=(11, 17, 32) if j == 0 else (226, 232, 240))
    d.text((40, 100), TITLE, font=font(42, True), fill=(248, 250, 252))
    d.text((42, 158), SUB, font=font(22), fill=(203, 213, 225))
    d.rounded_rectangle([40, 205, w - 40, h - 40], 28, fill=(255, 255, 255, 18), outline=(255, 255, 255, 55))
    x0, y0, x1, y1 = 70, 245, w - 70, h - 80
    if KIND == "ribbons":
        mixes = [(0.34, 0.28, 0.14, 0.16), (0.52, 0.24, 0.10, 0.06), (0.18, 0.55, 0.12, 0.05), (0.06, 0.08, 0.20, 0.58)]
        cols = [hx("#f59e0b"), hx("#38bdf8"), hx("#34d399"), hx("#64748b")]
        for r, mix in enumerate(mixes):
            y = y0 + r * ((y1 - y0) // 4) + 8; hh = (y1 - y0) // 4 - 26
            x = x0 + int(24 * math.sin(t * 6.28 + r))
            for seg, c in zip(mix, cols):
                segw = int((x1 - x0 - 90) * seg)
                d.rounded_rectangle([x, y, x + segw, y + hh], 14, fill=c + (235,))
                x += segw + 6
    elif KIND == "shelves":
        for s in range(4):
            sx = x0 + s * ((x1 - x0) // 4) + 8; sw = (x1 - x0) // 4 - 26
            for lv in range(4):
                y = y1 - (lv + 1) * ((y1 - y0) // 4) + 14
                d.rounded_rectangle([sx, y + 34, sx + sw, y + 44], 5, fill=hx("#22d3ee") + (220,))
                for k in range(6):
                    cx = sx + 16 + k * (sw - 24) // 5
                    grow = 10 + int(6 * math.sin(t * 6.28 + s + lv + k))
                    d.ellipse([cx - grow, y + 34 - grow * 2, cx + grow, y + 34], fill=hx("#4ade80") + (240,))
            d.rectangle([sx, y0 + 6, sx + 5, y1], fill=(255, 255, 255, 90))
            d.rectangle([sx + sw - 5, y0 + 6, sx + sw, y1], fill=(255, 255, 255, 90))
    else:
        cx, cy = (x0 + x1) // 2 - 170, (y0 + y1) // 2
        cols = [hx("#38bdf8"), hx("#a3e635"), hx("#f59e0b"), hx("#e879f9"), hx("#94a3b8")]
        shares = [0.34, 0.18, 0.26, 0.12, 0.10]; ang = -90 + t * 360
        for sh, c in zip(shares, cols):
            d.arc([cx - 125, cy - 125, cx + 125, cy + 125], ang, ang + sh * 352, fill=c + (255,), width=34)
            ang += sh * 360
        d.text((cx - 55, cy - 26), BIG, font=font(46, True), fill=ac)
        for i, c in enumerate(cols):
            y = y0 + 20 + i * 52
            d.rounded_rectangle([cx + 200, y, cx + 228, y + 28], 8, fill=c + (255,))
            d.rounded_rectangle([cx + 242, y + 4, cx + 242 + int(520 * shares[i]), y + 24], 10, fill=(255, 255, 255, 70))
    if KIND != "loops":
        d.text((x1 - 260, y0 - 34), BIG, font=font(36, True), fill=ac)
    return img
def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1200, 675, 0.12).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(800, 450, i / 16) for i in range(16)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=110, loop=0)
    print("assets ok")
if __name__ == "__main__": main()
