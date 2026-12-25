kill @e[tag=eld_texto,distance=..160]
ponto limpar
terreno proteger 7
execute positioned ~4 ~1 ~58 run ponto lobby
execute positioned ~0 ~1 ~0 run ponto dungeon-comecar
summon minecraft:text_display ~4 ~2.6 ~58 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Voltar ao Lobby", "color": "aqua", "bold": true}}
summon minecraft:text_display ~0 ~2.6 ~0 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Começar a Masmorra", "color": "aqua", "bold": true}}
say Pronto: a Masmorra.
say As sete ilhas estão de pé. Use /lobby.
forceload remove ~-77 ~-78 ~3 ~2
forceload remove ~-77 ~3 ~3 ~82
forceload remove ~4 ~-78 ~83 ~2
forceload remove ~4 ~3 ~83 ~82
