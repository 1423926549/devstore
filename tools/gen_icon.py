# DevStore icon generator (run with python, requires Pillow)
from PIL import Image, ImageDraw
import os

S = 1024
c1 = (109, 94, 252)
c2 = (143, 92, 247)

# vertical-diagonal gradient
base = Image.new("RGB", (S, S))
px = base.load()
for y in range(S):
    for x in range(S):
        t = (x + y) / (2 * S)
        px[x, y] = (
            int(c1[0] + (c2[0] - c1[0]) * t),
            int(c1[1] + (c2[1] - c1[1]) * t),
            int(c1[2] + (c2[2] - c1[2]) * t),
        )

mask = Image.new("L", (S, S), 0)
d = ImageDraw.Draw(mask)
d.rounded_rectangle([0, 0, S, S], radius=int(S * 0.225), fill=255)

img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
img.paste(base, (0, 0), mask)

d = ImageDraw.Draw(img)
cx, cy = S // 2, S // 2
W, H = int(S * 0.30), int(S * 0.17)

def diamond(cy):
    return [(cx, cy - H), (cx + W, cy), (cx, cy + H), (cx - W, cy)]

# top filled layer
d.polygon(diamond(cy - int(S * 0.17)), fill=(255, 255, 255, 245))

# two chevron outlines below
def chevron(cy):
    d.line([(cx - W, cy - H // 2), (cx, cy + H // 2), (cx + W, cy - H // 2)],
           fill=(255, 255, 255, 225), width=int(S * 0.045), joint="curve")

chevron(cy + int(S * 0.03))
chevron(cy + int(S * 0.16))

os.makedirs("src-tauri/icons", exist_ok=True)
img.save("src-tauri/icons/icon.png")
img.resize((32, 32), Image.LANCZOS).save("src-tauri/icons/32x32.png")
img.resize((128, 128), Image.LANCZOS).save("src-tauri/icons/128x128.png")
img.resize((256, 256), Image.LANCZOS).save("src-tauri/icons/128x128@2x.png")
img.resize((256, 256), Image.LANCZOS).save(
    "src-tauri/icons/icon.ico",
    sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
)
print("icons written")
