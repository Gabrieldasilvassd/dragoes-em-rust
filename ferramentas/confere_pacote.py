"""Confere se o pacote de recursos servido leva toda a arte do mod. Uso: confere_pacote.py pasta-ou-zip"""
import json, sys, zipfile
from pathlib import Path
A = Path(__file__).resolve().parents[1] / 'mods/eldravar/resources/assets/eldravar'; alvo = Path(sys.argv[1])
z = zipfile.ZipFile(alvo if alvo.is_file() else max(alvo.rglob('resource-pack-*.zip'), key=lambda p: p.stat().st_mtime)); tem = set(z.namelist()); ruins = []
quer = [f'assets/eldravar/{p.relative_to(A).as_posix()}' for d in ('items', 'models', 'textures') for p in (A / d).rglob('*') if p.is_file()]
ruins += [q for q in quer if q not in tem]
for q in (q for q in quer if q in tem and '/items/' in q):  # cada item tem de apontar para um modelo que está no pacote
    m = json.loads(z.read(q))['model'].get('model', '')
    if not isinstance(m, str) or f"assets/{m.replace(':', '/models/')}.json" not in tem: ruins.append(f'{q} -> {m}')
iguais = sum(json.loads(z.read(q)).get('elements') == json.loads((A / q[16:]).read_text(encoding='utf-8')).get('elements') for q in quer if q in tem and '/models/' in q)
print(len(quer), 'arquivos;', len(ruins), 'com problema;', iguais, 'modelos com a mesma forma;', ruins[:8]); sys.exit(bool(ruins))
