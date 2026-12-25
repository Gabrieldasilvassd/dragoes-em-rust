kill @e[tag=eld_texto,distance=..120]
ponto limpar
torre fundar sol
execute positioned ~0 ~-8 ~77 run ponto dungeon-sol
summon minecraft:text_display ~0 ~-6.2 ~77 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Entrar na Torre do Sol Caído", "color": "gold", "bold": true}}
say Pronto: Torre do Sol Caído
forceload remove ~-110 ~-110 ~2 ~2
forceload remove ~-110 ~3 ~2 ~114
forceload remove ~3 ~-110 ~114 ~2
forceload remove ~3 ~3 ~114 ~114
