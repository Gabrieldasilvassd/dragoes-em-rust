"""Publica uma versão nova: python publica.py 1.0.1 "o que mudou". Quem já tem o launcher recebe sozinho ao abrir."""
import sys, re, hashlib, subprocess, shutil
from pathlib import Path
A = Path(__file__).parent; G = A.parent / 'isle-of-berk-rust'; v, nota = sys.argv[1:3]
assert re.fullmatch(r'\d+\.\d+\.\d+', v), 'use uma versão como 1.0.1'
f = A / 'Launcher.cs'; s = f.read_text(encoding='utf-8'); velha = tuple(map(int, re.search(r'AssemblyVersion\("([\d.]+)"', s)[1].split('.')[:3]))
assert tuple(map(int, v.split('.'))) >= velha, 'a versão precisa ser maior que a atual'
f.write_text(re.sub(r'AssemblyVersion\("[\d.]+"', f'AssemblyVersion("{v}.0"', s), encoding='utf-8', newline='\n')
roda = lambda *c, d=A: subprocess.run(c, cwd=d, check=True)
roda(sys.executable, 'monta.py', '--publico'); roda(sys.executable, 'mrpack.py'); roda(sys.executable, 'zip_manual.py')
base = f'https://github.com/Gabrieldasilvassd/dragoes-em-rust/releases/download/launcher-{v}/'; exe = A / 'build/publico/Instalar-Eldravar.exe'; comp = A / 'build/moddedmc-companion.jar'; shutil.copy(A / 'build/companion.jar', comp)
sha = lambda p: hashlib.sha512(p.read_bytes()).hexdigest()
lista = f'#launcher|{v}.0|{sha(exe)}|{exe.stat().st_size}|{base}{exe.name}\n' + (A / 'pacote.txt').read_text(encoding='utf-8').replace('|interno', f'|{base}{comp.name}')
# Primeiro os arquivos, depois a lista: assim ninguém recebe um endereço que ainda não existe.
roda('gh', 'release', 'create', f'launcher-{v}', str(exe), str(comp), str(exe.with_name('Eldravar.mrpack')), str(exe.with_name('Eldravar-manual.zip')), '--repo', 'Gabrieldasilvassd/dragoes-em-rust', '--title', f'Launcher de Eldravar {v}', '--notes', nota)
(G / 'launcher').mkdir(exist_ok=True)
for n in ('Launcher.cs', 'monta.py', 'publica.py', 'mrpack.py', 'zip_manual.py', 'leia-me-zip.txt', 'licencas-zip.txt', 'guia_arte.py', 'arte.py', 'fundo.py', 'fundo.png', 'fundo.jpg', 'card-reino.jpg', 'card-arena.jpg', 'card-porto.jpg', 'icone.png', 'novidades.txt'): shutil.copy(A / n, G / 'launcher' / n)
(G / 'launcher/pacote.txt').write_text(lista, encoding='utf-8', newline='\n')
roda('git', 'add', 'launcher', 'README.md', d=G); roda('git', 'commit', '-m', f'Launcher {v}: {nota}\n\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>', d=G); roda('git', 'push', d=G)
