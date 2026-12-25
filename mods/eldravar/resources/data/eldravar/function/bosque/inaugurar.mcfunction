kill @e[tag=eld_texto,distance=..160]
ponto limpar
terreno proteger 8
execute positioned ~4 ~1 ~62 run ponto lobby
summon minecraft:text_display ~4 ~2.6 ~62 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Voltar ao Lobby", "color": "aqua", "bold": true}}
say Pronto: o Bosque Sombrio.
schedule function eldravar:zonas/cripta 1s
forceload remove ~-96 ~-97 ~16 ~15
forceload remove ~-96 ~16 ~16 ~127
forceload remove ~17 ~-97 ~128 ~15
forceload remove ~17 ~16 ~128 ~127
