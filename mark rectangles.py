#!/usr/bin/env python3

import re
import argparse
from PIL import Image, ImageDraw

COLOR_RE = re.compile(
    r"--- Color (\d+): \((\d+), (\d+), (\d+)\) ---"
)

RECT_RE = re.compile(
    r"Found rectangle at x=(\d+) y=(\d+) width=(\d+) height=(\d+)"
)

def parse_output(path):
    rectangles = []
    current_color = None

    with open(path, "r", encoding="utf-8") as f:
        for line in f:
            color_match = COLOR_RE.search(line)
            if color_match:
                idx, r, g, b = color_match.groups()
                current_color = {
                    "index": int(idx),
                    "color": (int(r), int(g), int(b))
                }
                continue

            rect_match = RECT_RE.search(line)
            if rect_match and current_color is not None:
                x, y, w, h = map(int, rect_match.groups())
                rectangles.append({
                    "color_index": current_color["index"],
                    "color": current_color["color"],
                    "x": x,
                    "y": y,
                    "w": w,
                    "h": h
                })

    return rectangles

def draw_rectangles(image_path, rectangles, out_path):
    img = Image.open(image_path).convert("RGB")
    draw = ImageDraw.Draw(img)

    for r in rectangles:
        x0 = r["x"]
        y0 = r["y"]
        x1 = x0 + r["w"] - 1
        y1 = y0 + r["h"] - 1

        # draw rectangle outline in the palette color
        draw.rectangle([x0, y0, x1, y1], outline=(0, 255, 0), width=1)

    img.save(out_path)

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("image", help="Original image")
    ap.add_argument("output", help="Command output file")
    ap.add_argument("--out", default="marked.png",
                    help="Output image with rectangles")
    args = ap.parse_args()

    rects = parse_output(args.output)

    if not rects:
        print("No rectangles found.")
        return

    print(f"Parsed {len(rects)} rectangles")

    draw_rectangles(args.image, rects, args.out)
    print(f"Saved marked image to {args.out}")

if __name__ == "__main__":
    main()