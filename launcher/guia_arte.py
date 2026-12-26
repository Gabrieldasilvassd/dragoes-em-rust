"""Desenha as duas ilustrações do guia de instalação manual."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
D = Path(__file__).parent.parent / 'isle-of-berk-rust/docs'; W = 'C:/Windows/Fonts/'
F = lambda n, b=0: ImageFont.truetype(W + ('segoeuib.ttf' if b else 'segoeui.ttf'), n)
FUNDO, CAIXA, LINHA, TXT, CINZA, OURO = '#12141c', '#1c202c', '#363c4e', '#f2efe6', '#a9afc0', '#e8c36a'
def pasta(d, x, y, nome, novo=False):
    c = OURO if novo else '#6d7488'
    d.rounded_rectangle((x, y, x + 34, y + 20), 5, fill=c); d.rounded_rectangle((x, y + 8, x + 76, y + 58), 6, fill=c)
    d.text((x + 94, y + 33), nome, font=F(26, novo), fill=TXT if novo else CINZA, anchor='lm')
def num(d, x, y, n): d.ellipse((x - 21, y - 21, x + 21, y + 21), fill=OURO); d.text((x, y - 1), str(n), font=F(24, 1), fill=FUNDO, anchor='mm')
im = Image.new('RGB', (1280, 560), FUNDO); d = ImageDraw.Draw(im)
for x, t, s in ((40, 'O ZIP aberto', 'Eldravar-manual.zip'), (720, 'A pasta do Minecraft', '%appdata%\\.minecraft')):
    d.rounded_rectangle((x, 40, x + 520, 520), 16, fill=CAIXA, outline=LINHA, width=2); d.text((x + 30, 62), t, font=F(30, 1), fill=TXT); d.text((x + 30, 104), s, font=F(22), fill=CINZA)
pasta(d, 75, 175, 'eldravar', True); pasta(d, 75, 265, 'versions', True)
for i, (n, v) in enumerate((('assets', 0), ('eldravar', 1), ('libraries', 0), ('versions', 1))): pasta(d, 755, 165 + i * 84, n, bool(v))
d.line((580, 250, 680, 250), fill=OURO, width=8); d.polygon(((676, 228), (708, 250), (676, 272)), fill=OURO); d.text((640, 292), 'copiar', font=F(24, 1), fill=OURO, anchor='mm')
im.save(D / 'manual-pastas.png', optimize=True)
im = Image.new('RGB', (1280, 700), FUNDO); d = ImageDraw.Draw(im)
d.rounded_rectangle((160, 30, 1120, 670), 16, fill=CAIXA, outline=LINHA, width=2); d.text((210, 56), 'Nova instalação', font=F(34, 1), fill=TXT)
for i, (r, v, b) in enumerate((('Nome', 'Eldravar', ''), ('Versão', 'Eldravar-26.3', ''), ('Diretório do jogo', '...\\.minecraft\\eldravar', 'Procurar'))):
    y = 125 + i * 140; num(d, 236, y + 72, i + 1); d.text((290, y), r, font=F(24), fill=CINZA)
    d.rounded_rectangle((290, y + 40, 1060 - (190 if b else 0), y + 104), 8, fill=FUNDO, outline=LINHA, width=2); d.text((314, y + 71), v, font=F(27), fill=TXT, anchor='lm')
    if b: d.rounded_rectangle((890, y + 40, 1060, y + 104), 8, fill=LINHA); d.text((975, y + 71), b, font=F(24, 1), fill=TXT, anchor='mm')
d.polygon(((1020, 192), (1040, 192), (1030, 206)), fill=CINZA) if 0 else None
d.polygon(((1016, 330), (1040, 330), (1028, 344)), fill=CINZA)
num(d, 806, 600, 4); d.rounded_rectangle((850, 566, 1060, 634), 8, fill='#3fa66b'); d.text((955, 599), 'Instalar', font=F(27, 1), fill='white', anchor='mm')
im.save(D / 'manual-instalacao.png', optimize=True)
