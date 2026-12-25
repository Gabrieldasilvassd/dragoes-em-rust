"""Monta Eldravar.mrpack: o mesmo pacote do launcher, para abrir no Modrinth App. Serve a quem o Windows não deixa abrir o instalador."""
import json, hashlib, zipfile, struct
from pathlib import Path
A = Path(__file__).parent; M = A.parent; B = A / 'build/publico'; B.mkdir(parents=True, exist_ok=True)
end = (A / 'endereco-publico.txt').read_text().strip(); real = (A / 'endereco.txt').read_text().strip().split(':')[0]; assert end.count(':') == 1
itens = [l.split('|') for l in (A / 'pacote.txt').read_text(encoding='utf-8').splitlines() if l and l[0] != '#']
F = []
for c, h, n, u in itens:
    if u == 'interno': continue
    d = (M / 'cliente-mods' / c).read_bytes(); assert hashlib.sha512(d).hexdigest() == h and len(d) == int(n), c
    F.append({'path': c, 'hashes': {'sha1': hashlib.sha1(d).hexdigest(), 'sha512': h}, 'env': {'client': 'required', 'server': 'unsupported'}, 'downloads': [u], 'fileSize': len(d)})
S = lambda t: struct.pack('>H', len(t.encode())) + t.encode(); T = lambda k, v: b'\x08' + S(k) + S(v)
servidores = b'\x0a' + S('') + b'\x09' + S('servers') + b'\x0a' + struct.pack('>i', 1) + T('name', 'Eldravar') + T('ip', end) + b'\0\0'
opcoes = 'lang:pt_br\nresourcePacks:' + json.dumps(['vanilla'] + ['file/' + c[14:] for c, *_ in itens if c.startswith('resourcepacks/')], ensure_ascii=False, separators=(',', ':')) + '\n'
versao = __import__('re').search(r'AssemblyVersion\("([\d.]+)\.0"', (A / 'Launcher.cs').read_text(encoding='utf-8'))[1]
indice = {'formatVersion': 1, 'game': 'minecraft', 'versionId': versao, 'name': 'Eldravar', 'files': F, 'dependencies': {'minecraft': '26.3', 'fabric-loader': '0.20.1'}}
with zipfile.ZipFile(B / 'Eldravar.mrpack', 'w', zipfile.ZIP_DEFLATED) as z:
    for n, d in {'modrinth.index.json': json.dumps(indice, ensure_ascii=False, indent=1), 'overrides/options.txt': opcoes, 'overrides/servers.dat': servidores, 'overrides/mods/moddedmc-companion.jar': (A / 'build/companion.jar').read_bytes()}.items(): z.writestr(n, d)
with zipfile.ZipFile(B / 'Eldravar.mrpack') as z: assert all(real.encode() not in z.read(n) for n in z.namelist()), 'o IP real entrou no pacote'
print('Eldravar.mrpack', versao, len(F), 'arquivos', (B / 'Eldravar.mrpack').stat().st_size, 'bytes')
