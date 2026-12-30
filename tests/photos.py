# Makes test photos taken "now": python -I photos.py <folder> <lat> <lng> <utc offset hours>
import sys, os, datetime
from PIL import Image, ImageDraw
out, lat, lng, off = sys.argv[1], float(sys.argv[2]), float(sys.argv[3]), int(sys.argv[4]); os.makedirs(out, exist_ok=True)
now = datetime.datetime.now(datetime.timezone(datetime.timedelta(hours=off)))
dms = lambda v: (int(v), int(v % 1 * 60), round(v * 3600 % 60, 2))
def shot(name, color, minutes, gps):
    im = Image.new("RGB", (2400, 1800), color); d = ImageDraw.Draw(im); d.ellipse((700, 400, 1700, 1400), fill=(255, 240, 220)); d.text((900, 850), name, fill=(60, 20, 40), font_size=110)
    e = Image.Exif(); t = (now - datetime.timedelta(minutes=minutes)).strftime("%Y:%m:%d %H:%M:%S"); e[306] = t; x = e.get_ifd(0x8769); x[36867] = t; x[36868] = t; x[36881] = x[36880] = f"{off:+03d}:00"
    if gps: g = e.get_ifd(0x8825); g[1] = "N"; g[2] = dms(lat); g[3] = "E"; g[4] = dms(lng)
    im.save(os.path.join(out, name + ".jpg"), exif=e, quality=85)
shot("IMG_place", (220, 90, 110), 1, True); shot("IMG_time", (110, 140, 210), 2, False); shot("Screenshot_1", (90, 90, 90), 1, False)
