#!/usr/bin/env python3
import sys, pathlib
from fontTools.ttLib import TTFont

src, out = map(pathlib.Path, sys.argv[1:3])
for f in sorted(src.glob("selawk*.ttf")):
    font = TTFont(f)
    for rec in font["name"].names:
        s = rec.toUnicode()
        if "Selawik" in s:
            rec.string = s.replace("Selawik", "SegoeUI" if rec.nameID == 6 else "Segoe UI")
    dst = out / f.name.replace("selawk", "segoeui")
    font.save(dst)
    print(dst, font["name"].getDebugName(1), "/", font["name"].getDebugName(2))
