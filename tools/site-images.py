# Turns the screenshots from site-shots.mjs into small WebP files for docs/. usage: python tools/site-images.py
from PIL import Image
import glob, os
for w in ("red", "pink"):
    src = f"test-out/site/{w}/"; os.makedirs(f"docs/img/{w}/play", exist_ok=True)
    for n in ("day", "tall", "stop", "habits-tall", "memories", "spent"):
        Image.open(src + n + ".png").convert("RGB").resize((720, 1558), Image.LANCZOS).save(f"docs/img/{w}/{n}.webp", quality=84, method=6)
    for f in glob.glob(src + "play-*.png"):
        Image.open(f).convert("RGB").resize((640, 1385), Image.LANCZOS).save(f"docs/img/{w}/play/{os.path.basename(f)[5:7]}.webp", quality=74, method=6)
    im = Image.open(src + "day.png").convert("RGB"); s = im.width / 390
    im.crop((int(0 * s), int(380 * s), int(390 * s), int(588 * s))).save(f"docs/img/{w}/words.webp", quality=86, method=6)
    im = Image.open(src + "play-19.png").convert("RGB"); s = im.width / 390
    im.crop((0, 0, int(390 * s), int(360 * s))).save(f"docs/img/{w}/meet.webp", quality=86, method=6)
