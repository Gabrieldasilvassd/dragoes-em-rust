kill @e[tag=eld_texto,distance=..160]
ponto limpar
terreno proteger 8
execute positioned ~4 ~1 ~66 run ponto lobby
summon minecraft:text_display ~4 ~2.6 ~66 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Voltar ao Lobby", "color": "aqua", "bold": true}}
say Pronto: a Cripta Esquecida.
schedule function eldravar:zonas/fornalha 1s
forceload remove ~-93 ~-97 ~3 ~15
forceload remove ~-93 ~16 ~3 ~127
forceload remove ~4 ~-97 ~99 ~15
forceload remove ~4 ~16 ~99 ~127
