kill @e[tag=eld_texto,distance=..160]
ponto limpar
terreno proteger 6
execute positioned ~0 ~1 ~26 run ponto lobby
summon minecraft:text_display ~0 ~2.6 ~26 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Voltar ao Lobby", "color": "aqua", "bold": true}}
say Pronto: a Arena de Duelo.
schedule function eldravar:zonas/pvp 1s
forceload remove ~-60 ~-58 ~4 ~6
forceload remove ~-60 ~7 ~4 ~70
forceload remove ~5 ~-58 ~68 ~6
forceload remove ~5 ~7 ~68 ~70
