#!/usr/bin/env python3
"""Prepara un carattere per il terminale: ui/fonts/<nome>.woff2 senza legature (che falsano la
larghezza delle celle) e ui/fonts/<nome>-box.woff2 con linee, blocchi e retini (U+2500-259F)
disegnati nella stessa cella. Il terzo argomento, facoltativo, cambia il nome interno del
carattere, come chiede la licenza OFL quando il nome originale è riservato. Servono a programmi come htop, mc e ai menu testuali.
Uso: python3 tools/cornici.py VT323-Regular.ttf vt323"""
import sys, unicodedata as U
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont

src = TTFont(sys.argv[1])
name = sys.argv[2]
from fontTools import subset
o = subset.Options(layout_features=[], hinting=True, name_IDs=["*"], notdef_outline=True)
sub = subset.Subsetter(o)
sub.populate(unicodes=[c for c in src.getBestCmap() if c < 0x2500 or c >= 0x25A0])
W = src["hmtx"][src.getBestCmap()[ord("0")]][0]
sub.subset(src)
if len(sys.argv) > 3:
    for r in src["name"].names:
        if r.nameID in (1, 3, 4, 6, 16, 18): r.string = sys.argv[3]
src.flavor = "woff2"; src.save(f"ui/fonts/{name}.woff2")
A, D = src["hhea"].ascent, src["hhea"].descent
H, CX, CY = A - D, W // 2, (A + D) // 2
L, HV, G = W * 0.1, W * 0.25, W * 0.15
glyphs, cmap, metrics = {}, {}, {}

def add(cp, rects):
    p = TTGlyphPen(None)
    for x0, y0, x1, y1 in rects:
        if x1 > x0 and y1 > y0:
            x0, y0, x1, y1 = map(round, (x0, y0, x1, y1))
            p.moveTo((x0, y0)); p.lineTo((x0, y1)); p.lineTo((x1, y1)); p.lineTo((x1, y0)); p.closePath()
    n = f"uni{cp:04X}"; g = glyphs[n] = p.glyph(); cmap[cp] = n
    metrics[n] = (W, min((x for x, _ in g.coordinates), default=0))

def arms(name):
    """Spessore dei quattro bracci dal nome Unicode: 0 assente, 1 sottile, 2 spesso, 3 doppio."""
    w = {"LIGHT": 1, "HEAVY": 2, "DOUBLE": 3, "SINGLE": 1, "ARC": 1}
    dirs = {"LEFT": "l", "RIGHT": "r", "UP": "u", "DOWN": "d", "HORIZONTAL": "lr", "VERTICAL": "ud"}
    a, cur, pend = dict.fromkeys("lrud", 0), 1, ""
    for t in name.replace("BOX DRAWINGS ", "").split():
        if t in w:
            cur = w[t]
            for c in pend: a[c] = cur
            pend = ""
        elif t in dirs:
            for c in dirs[t]: a[c] = cur
            pend += dirs[t]
        elif t == "AND": pend = ""
    # "DOWN LIGHT AND RIGHT HEAVY": il peso segue la direzione, e così lo riassegna
    return a

def box(a):
    r = []
    for d, w in a.items():
        if not w: continue
        for off, t in {1: [(0, L)], 2: [(0, HV)], 3: [(-G, L), (G, L)]}[w]:
            o = max((HV if x == 2 else L if x == 1 else 2 * G + L) for x in a.values()) / 2
            if d in "lr": r.append((0 if d == "l" else CX - o, CY + off - t / 2, CX + o if d == "l" else W, CY + off + t / 2))
            else: r.append((CX + off - t / 2, D if d == "d" else CY - o, CX + off + t / 2, CY + o if d == "d" else A))
    return r

def double(a):
    """Angoli e incroci doppi: le linee si fermano dove incontrano l'altra."""
    r, hd, vd = [], 3 in (a["l"], a["r"]), 3 in (a["u"], a["d"])
    hs, vs = ((G, -G) if hd else (0,)), ((-G, G) if vd else (0,))
    l, rr, u, d = (bool(a[k]) for k in "lrud"); h = L / 2
    for y in hs:
        inner = (u and y > 0 or d and y < 0 or not hd) and (u and d or not hd or (u if y > 0 else d))
        if l and rr:
            if vd and ((u and y >= 0) or (d and y <= 0)) and (hd or u and d):
                r += [(0, CY + y - h, CX - G + h, CY + y + h), (CX + G - h, CY + y - h, W, CY + y + h)]
            else: r.append((0, CY + y - h, W, CY + y + h))
        elif l: r.append((0, CY + y - h, (CX + vs[0] if hd and inner and len(vs) > 1 else CX + vs[-1]) + h, CY + y + h))
        elif rr: r.append(((CX + vs[-1] if hd and inner and len(vs) > 1 else CX + vs[0]) - h, CY + y - h, W, CY + y + h))
    for x in vs:
        inner = (l and x < 0 or rr and x > 0)
        if u and d:
            if hd and ((l and x <= 0) or (rr and x >= 0)) and (vd or l and rr):
                r += [(CX + x - h, D, CX + x + h, CY - G + h), (CX + x - h, CY + G - h, CX + x + h, A)]
            else: r.append((CX + x - h, D, CX + x + h, A))
        elif u: r.append((CX + x - h, (CY + G if vd and inner and hd else CY + min(hs)) - h, CX + x + h, A))
        elif d: r.append((CX + x - h, D, CX + x + h, (CY - G if vd and inner and hd else CY + max(hs)) + h))
    return r

for cp in range(0x2500, 0x2580):
    n = U.name(chr(cp))
    if "DIAGONAL" in n: continue
    if "DASH" in n:
        k = {"DOUBLE": 2, "TRIPLE": 3, "QUADRUPLE": 4}[next(t for t in n.split() if t in ("DOUBLE", "TRIPLE", "QUADRUPLE"))]
        t = HV if "HEAVY" in n else L
        add(cp, [(i * W / k + 20, CY - t / 2, (i + 1) * W / k - 20, CY + t / 2) if "HORIZ" in n else (CX - t / 2, D + i * H / k + 30, CX + t / 2, D + (i + 1) * H / k - 30) for i in range(k)])
        continue
    a = arms(n)
    add(cp, double(a) if 3 in a.values() else box(a))
for i in range(1, 9): add(0x2580 + i, [(0, D, W, D + H * i / 8)])
add(0x2580, [(0, CY, W, A)])
for i in range(1, 8): add(0x2590 - i, [(0, D, W * i / 8, A)])
add(0x2590, [(CX, D, W, A)]); add(0x2594, [(0, A - H / 8, W, A)]); add(0x2595, [(W * 7 / 8, D, W, A)])
for cp, f in ((0x2591, lambda x, y: x % 2 == 0 and y % 2 == 0), (0x2592, lambda x, y: (x + y) % 2 == 0), (0x2593, lambda x, y: not (x % 2 and y % 2))):
    add(cp, [(x * W / 8, D + y * H / 20, (x + 1) * W / 8, D + (y + 1) * H / 20) for x in range(8) for y in range(20) if f(x, y)])
Q = {"UL": (0, CY, CX, A), "UR": (CX, CY, W, A), "LL": (0, D, CX, CY), "LR": (CX, D, W, CY)}
for i, q in enumerate(["LL", "LR", "UL", "UL LL LR", "UL LR", "UL UR LL", "UL UR LR", "UR", "UR LL", "UR LL LR"]): add(0x2596 + i, [Q[x] for x in q.split()])

p = TTGlyphPen(None); glyphs[".notdef"] = p.glyph(); metrics[".notdef"] = (W, 0)
fb = FontBuilder(src["head"].unitsPerEm, isTTF=True)
fb.setupGlyphOrder([".notdef"] + [g for g in glyphs if g != ".notdef"]); fb.setupCharacterMap(cmap); fb.setupGlyf(glyphs)
fb.setupHorizontalMetrics(metrics); fb.setupHorizontalHeader(ascent=A, descent=D); fb.setupNameTable({"familyName": "SumBox " + name, "styleName": "Regular"})
fb.setupOS2(sTypoAscender=A, sTypoDescender=D, usWinAscent=A, usWinDescent=-D); fb.setupPost()
fb.font.flavor = "woff2"; fb.save(f"ui/fonts/{name}-box.woff2"); print(len(cmap), "caratteri")
