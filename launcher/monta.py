"""Monta o Eldravar.exe. O endereço do servidor vem de endereco.txt, que fica fora do GitHub.
Com --publico usa endereco-publico.txt (vazio até existir um endereço protegido) e grava em build/publico."""
import sys, json, hashlib, subprocess, urllib.request, urllib.parse, glob, shutil
from pathlib import Path
from PIL import Image
A = Path(__file__).parent; M = A.parent; B = A / 'build'; B.mkdir(exist_ok=True)
publico = '--publico' in sys.argv; END = A / ('endereco-publico.txt' if publico else 'endereco.txt'); e = END.read_text().strip()
assert e.count(':') == 1 or publico and not e, f'escreva ip:porta em {END.name}'
EXE = B / 'publico/Instalar-Eldravar.exe' if publico else A / 'Instalar-Eldravar.exe'; EXE.parent.mkdir(exist_ok=True)
pega = lambda u: json.loads(urllib.request.urlopen(urllib.request.Request(u, headers={'User-Agent': 'EldravarLauncher/1.0'}), timeout=60).read())
sha = lambda p: hashlib.sha512(p.read_bytes()).hexdigest()
comp = max((p for p in (M / 'src/companion/build/libs').glob('*.jar') if 'sources' not in p.name), key=lambda p: p.stat().st_size); shutil.copy(comp, B / 'companion.jar')
L = ['# pasta/arquivo|sha512|bytes|endereco', f'mods/moddedmc-companion.jar|{sha(comp)}|{comp.stat().st_size}|interno']
ordem = ['Excalibur', 'Fresh', 'EFA', 'FA+']
for p in sorted((M / 'cliente-mods/mods').glob('*.jar')) + sorted((M / 'cliente-mods/resourcepacks').glob('*.zip'), key=lambda p: [p.name.startswith(o) for o in ordem].index(True)) + sorted((M / 'cliente-mods/shaderpacks').glob('*.zip')):
    h = sha(p); f = next(f for f in pega(f'https://api.modrinth.com/v2/version_file/{h}?algorithm=sha512')['files'] if f['hashes']['sha512'] == h)
    L.append(f'{p.parent.name}/{p.name}|{h}|{p.stat().st_size}|{f["url"]}')
(A / 'pacote.txt').write_text('\n'.join(L) + '\n', encoding='utf-8')
v = pega('https://meta.fabricmc.net/v2/versions/loader/26.3/0.20.1/profile/json'); v['id'] = 'Eldravar-26.3'; v['arguments']['game'] = ['--quickPlayMultiplayer', '@ENDERECO@']
(B / 'versao.json').write_text(json.dumps(v), encoding='utf-8')
assert Image.open(A / 'fundo.jpg').size == (1000, 580)
Image.open(A / 'icone.png').resize((256, 256), 0).save(B / 'icone.ico', sizes=[(16, 16), (32, 32), (48, 48), (256, 256)])
R = {'companion.jar': B / 'companion.jar', 'versao.json': B / 'versao.json', 'fundo.jpg': A / 'fundo.jpg', **{f'card-{n}.jpg': A / f'card-{n}.jpg' for n in ('reino', 'arena', 'porto')}, 'pacote.txt': A / 'pacote.txt', 'novidades.txt': A / 'novidades.txt', 'endereco.txt': END}
subprocess.run([r'C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe', '/nologo', '/codepage:65001', '/target:winexe', '/optimize', '/platform:anycpu', f'/win32icon:{B / "icone.ico"}', f'/out:{EXE}', '/r:System.Web.Extensions.dll', '/r:Microsoft.CSharp.dll', '/r:System.IO.Compression.dll', '/r:System.IO.Compression.FileSystem.dll', '/r:System.Core.dll', *[f'/resource:{p},{n}' for n, p in R.items()], str(A / 'Launcher.cs')], check=True)
real = (A / 'endereco.txt').read_text().strip().split(':')[0] if publico else ''; dados = EXE.read_bytes()
assert not real or real.encode() not in dados and real.encode('utf-16le') not in dados, 'o IP real entrou no instalador público'
print(EXE.name, EXE.stat().st_size, 'bytes', len(L) - 1, 'itens')
