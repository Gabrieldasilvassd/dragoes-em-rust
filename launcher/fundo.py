"""Fundo e miniaturas do launcher: prints do próprio reino, transformados em noite."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter, ImageChops, ImageEnhance
import random
A = Path(__file__).parent; P = A.parent / 'prints'; W, H = 1000, 580
im = Image.open(P / 'castelo.png').convert('RGB'); r = max(W / im.width, H / im.height); im = im.resize((round(im.width * r), round(im.height * r)), Image.LANCZOS); im = im.crop(((im.width - W) // 2, 0, (im.width - W) // 2 + W, H))
# céu: azul claro ligado ao topo da imagem
ceu = Image.new('L', (W, H), 0); q = im.load(); m = ceu.load()
for x in range(W):
    for y in range(H):
        a, b, c = q[x, y]
        if c > 205 and c - a > 25 and b > 125: m[x, y] = 255
        elif y > 40: break
for x in range(W):  # sobras de céu entre as torres
    for y in range(345):
        a, b, c = q[x, y]
        if c > 225 and b > 150 and c - a > 40: m[x, y] = 255
ceu = ceu.filter(ImageFilter.MaxFilter(3)).filter(ImageFilter.GaussianBlur(.7))
noite = ImageEnhance.Color(im).enhance(.42); noite = ImageChops.multiply(noite, Image.new('RGB', (W, H), (92, 104, 138)))
lz = Image.new('L', (W, H), 0); l = lz.load()  # janelas acesas
for x in range(W):
    for y in range(H):
        a, b, c = q[x, y]
        if a > 120 and b > 115 and c < 95 and abs(a - b) < 40 and y < 330: l[x, y] = 255
brilho = Image.composite(Image.new('RGB', (W, H), (255, 190, 92)), Image.new('RGB', (W, H)), lz)
noite = ImageChops.screen(noite, brilho); noite = ImageChops.screen(noite, brilho.filter(ImageFilter.GaussianBlur(9))); noite = ImageChops.screen(noite, brilho.filter(ImageFilter.GaussianBlur(3)))
fim = Image.new('RGB', (W, H)); d = ImageDraw.Draw(fim)
for y in range(H): k = min(1, y / 260); d.line((0, y, W, y), fill=tuple(round(a + (b - a) * k) for a, b in zip((7, 8, 13), (27, 32, 50))))
s = random.Random(7)
for _ in range(150): x, y, v = s.randrange(W), s.randrange(250), s.randrange(60, 190); t = s.choice((1, 1, 1, 2)); d.rectangle((x, y, x + t - 1, y + t - 1), fill=(v, v, min(255, v + 14)))
lua = Image.new('RGB', (W, H)); ImageDraw.Draw(lua).rectangle((770, 84, 827, 141), fill=(236, 232, 214)); fim = ImageChops.screen(fim, lua.filter(ImageFilter.GaussianBlur(34))); fim = ImageChops.screen(fim, lua.filter(ImageFilter.GaussianBlur(10))); fim.paste((240, 236, 220), (770, 84, 828, 142)); d = ImageDraw.Draw(fim)
for x, y, w, h in ((778, 92, 14, 14), (806, 100, 7, 7), (792, 120, 21, 14), (778, 120, 7, 7)): d.rectangle((x, y, x + w - 1, y + h - 1), fill=(216, 211, 194))
fim.paste(noite, (0, 0), ImageChops.invert(ceu)); fim.save(A / 'fundo.jpg', quality=93, subsampling=0)
for n, f in (('reino', 'praca'), ('arena', 'arena'), ('porto', 'porto')):
    c = Image.open(P / f'{f}.png').convert('RGB'); c = c.crop((0, 40, 1280, 680)).resize((320, 160), Image.LANCZOS); ImageEnhance.Brightness(ImageEnhance.Color(c).enhance(.75)).enhance(.8).save(A / f'card-{n}.jpg', quality=90)
