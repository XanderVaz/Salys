# Draws the Salys icon: writes icon.png and salys.ico.  Needs: pip install pillow
from pathlib import Path
from PIL import Image, ImageDraw

S = [(68,31),(62,21),(34,19),(32,36),(30,50),(48,49),(58,53),(72,58),(70,80),(50,79),(40,79),(34,75),(31,68)]
K = 10.24
img = Image.new("RGBA", (1024, 1024))
d = ImageDraw.Draw(img)
d.ellipse((0, 0, 1023, 1023), fill=(26, 115, 232, 255))
r = 6 * K
for i in range(0, 12, 3):
    a, b, c, e = S[i:i+4]
    for n in range(301):
        t = n / 300; u = 1 - t
        x, y = (K*(u**3*a[j] + 3*u*u*t*b[j] + 3*u*t*t*c[j] + t**3*e[j]) for j in (0, 1))
        d.ellipse((x-r, y-r, x+r, y+r), fill="white")
out = Path(__file__).parent
img.resize((512, 512), Image.LANCZOS).save(out / "icon.png")
img.resize((256, 256), Image.LANCZOS).save(out / "salys.ico", sizes=[(s, s) for s in (16,20,24,32,40,48,64,128,256)])
