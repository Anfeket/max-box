#!/usr/bin/env python3

import argparse
import subprocess
from PIL import Image
import sys

FILTER_STRING = "No rectangle found"

def get_colors(img):
    w, h = img.size
    colors = img.getcolors(w * h)
    if colors is not None:
        return [c[1] for c in colors]

    # fallback: ordered unique
    seen = {}
    for p in img.getdata():
        if p not in seen:
            seen[p] = True
    return list(seen.keys())

def build_mask_string(pixels, width, height, target_color):
    lines = []
    for y in range(height):
        row = pixels[y * width:(y + 1) * width]
        lines.append(''.join('1' if px == target_color else '0' for px in row))
    return '\n'.join(lines)

def run_for_each_color(path, command, outfile):
    img = Image.open(path).convert("RGB")
    w, h = img.size
    pixels = list(img.getdata())
    colors = get_colors(img)

    with open(outfile, "a", encoding="utf-8") as f:
        for i, color in enumerate(colors, 1):
            mask = build_mask_string(pixels, w, h, color)

            proc = subprocess.run(
                command,
                input=mask.encode("utf-8"),
                shell=True,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE
            )

            stdout = proc.stdout.decode("utf-8", errors="replace")
            stderr = proc.stderr.decode("utf-8", errors="replace")

            # filter unwanted outputs
            if FILTER_STRING in stdout:
                continue

            header = f"--- Color {i}: {color} ---\n"

            # tee to file
            f.write(header)
            f.write(stdout)
            f.write("\n")

            # print to console
            print(header, end="")
            print(stdout, end="")

            if stderr:
                print("[stderr]", file=sys.stderr)
                print(stderr, file=sys.stderr)

            print()

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("image", help="Path to image")
    ap.add_argument("command", help="Command to run (stdin = 1/0 mask)")
    ap.add_argument("--out", default="command_output.txt",
                    help="File to tee output into (append)")
    args = ap.parse_args()

    run_for_each_color(args.image, args.command, args.out)

if __name__ == "__main__":
    main()
