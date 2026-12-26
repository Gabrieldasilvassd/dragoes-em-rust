"""Monta Eldravar-manual.zip: pastas prontas para copiar na .minecraft, sem nenhum programa. Só leva o que a licença deixa redistribuir."""
import hashlib, json, re, zipfile
from pathlib import Path
A = Path(__file__).parent; M = A.parent; B = A / 'build/publico'; B.mkdir(parents=True, exist_ok=True)
end = (A / 'endereco-publico.txt').read_text().strip(); real = (A / 'endereco.txt').read_text().strip().split(':')[0]; assert end.count(':') == 1
# Fora do ZIP: o autor não deixa redistribuir (ou só pelo site dele). O guia leva a pessoa à página oficial de cada um.
FORA = ('bettercombat', 'emf_compat_better_combat', 'notenoughanimations', 'Excalibur', 'EFA ', 'FA+Player', 'Complementary')
itens = [l.split('|') for l in (A / 'pacote.txt').read_text(encoding='utf-8').splitlines() if l and l[0] != '#']
vai = [i for i in itens if not i[0].split('/')[1].startswith(FORA)]; assert len(itens) - len(vai) == len(FORA)
with zipfile.ZipFile(B / 'Eldravar.mrpack') as z: servidores = z.read('overrides/servers.dat')
texturas = [c[14:] for c, *_ in vai if c.startswith('resourcepacks/')]
S = {f'versions/Eldravar-26.3/Eldravar-26.3.json': (A / 'build/versao.json').read_text(encoding='utf-8').replace('@ENDERECO@', end).encode(),
     'eldravar/servers.dat': servidores,
     'eldravar/options.txt': ('lang:pt_br\nresourcePacks:' + json.dumps(['vanilla'] + ['file/' + t for t in texturas], ensure_ascii=False, separators=(',', ':')) + '\n').encode(),
     'eldravar/LICENCAS.txt': (A / 'licencas-zip.txt').read_bytes(), 'LEIA-ME.txt': (A / 'leia-me-zip.txt').read_text(encoding='utf-8').replace('\n', '\r\n').encode('utf-8-sig')}
for c, h, n, u in vai:
    d = (A / 'build/companion.jar' if u == 'interno' else M / 'cliente-mods' / c).read_bytes(); assert hashlib.sha512(d).hexdigest() == h and len(d) == int(n), c
    S['eldravar/' + c] = d
assert all(real.encode() not in d for d in S.values()), 'o IP real entrou no pacote'
assert not [n for n in S if re.search(r'\.(exe|bat|cmd|ps1|vbs|lnk|reg|dll|msi)$', n)], 'o ZIP não pode ter programa'
json.loads(S['versions/Eldravar-26.3/Eldravar-26.3.json'])
with zipfile.ZipFile(B / 'Eldravar-manual.zip', 'w', zipfile.ZIP_DEFLATED) as z:
    for n, d in S.items(): z.writestr(n, d)
print(*S, sep='\n'); print('Eldravar-manual.zip', (B / 'Eldravar-manual.zip').stat().st_size, 'bytes')
