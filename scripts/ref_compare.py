#!/usr/bin/env python3
"""Pixel-mismatch vs Timendus reference PNG.

Usage: ref_compare.py <ours.ppm> <ref.png>
Prints the mismatch pixel count (64x32 grid) and exits 0.
Reference PNGs are 768x384 (12px blocks); downsampled by block majority of yellow mask.
"""
import sys
from PIL import Image
import numpy as np

ppm_path, ref_path = sys.argv[1], sys.argv[2]
data = open(ppm_path, 'rb').read()
marker = b'255\n'
hdr_end = data.index(marker) + len(marker)
pix = data[hdr_end:]
arr = np.frombuffer(pix, dtype=np.uint8).reshape(32, 64, 3)
ours = arr[:, :, 0] > 0
im = Image.open(ref_path).convert('RGB')
a = np.asarray(im)
ref = np.zeros((32, 64), dtype=bool)
for y in range(32):
    for x in range(64):
        block = a[y * 12:(y + 1) * 12, x * 12:(x + 1) * 12]
        ref[y, x] = ((block[:, :, 0] > 200) & (block[:, :, 1] > 200)).mean() > 0.5
print(int((ours != ref).sum()))
