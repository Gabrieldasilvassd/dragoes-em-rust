kill @e[tag=eld_texto,distance=..160]
ponto limpar
terreno proteger 9
execute positioned ~0 ~1 ~-62 run ponto roleta-girar
execute positioned ~51 ~1 ~4 run ponto jogo-chao
execute positioned ~-55 ~1 ~-50 run ponto jogo-luzes
execute positioned ~68 ~1 ~-44 run ponto jogo-torre
execute positioned ~-77 ~1 ~-40 run ponto ir-duelo
execute positioned ~-77 ~1 ~-24 run ponto ir-pvp
execute positioned ~-77 ~1 ~-8 run ponto ir-bosque
execute positioned ~-77 ~1 ~8 run ponto ir-cripta
execute positioned ~-77 ~1 ~24 run ponto ir-fornalha
execute positioned ~-77 ~1 ~40 run ponto ir-masmorra
execute positioned ~-49 ~1 ~40 run ponto missao
execute positioned ~-45 ~1 ~55 run ponto banco
execute positioned ~-60 ~1 ~34 run ponto mercado
execute positioned ~24 ~1 ~28 run ponto efeitos
execute positioned ~-24 ~1 ~28 run ponto evoluir
execute positioned ~8 ~1 ~80 run ponto warp
execute positioned ~-8 ~1 ~80 run ponto historia
summon minecraft:text_display ~0 ~2.6 ~-62 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Roleta da Sorte", "color": "aqua", "bold": true}}
summon minecraft:text_display ~51 ~2.6 ~4 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Chão que Some", "color": "aqua", "bold": true}}
summon minecraft:text_display ~-55 ~2.6 ~-50 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Caça às Luzes", "color": "aqua", "bold": true}}
summon minecraft:text_display ~68 ~2.6 ~-44 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Corrida da Torre", "color": "aqua", "bold": true}}
summon minecraft:text_display ~-77 ~2.6 ~-40 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Arena de Duelo", "color": "aqua", "bold": true}}
summon minecraft:text_display ~-77 ~2.6 ~-24 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Campo de Batalha", "color": "aqua", "bold": true}}
summon minecraft:text_display ~-77 ~2.6 ~-8 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Bosque Sombrio", "color": "aqua", "bold": true}}
summon minecraft:text_display ~-77 ~2.6 ~8 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Cripta Esquecida", "color": "aqua", "bold": true}}
summon minecraft:text_display ~-77 ~2.6 ~24 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Fornalha", "color": "aqua", "bold": true}}
summon minecraft:text_display ~-77 ~2.6 ~40 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Masmorra", "color": "aqua", "bold": true}}
summon minecraft:text_display ~-49 ~2.6 ~40 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Missões", "color": "aqua", "bold": true}}
summon minecraft:text_display ~-45 ~2.6 ~55 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Banco", "color": "aqua", "bold": true}}
summon minecraft:text_display ~-60 ~2.6 ~34 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Mercado", "color": "aqua", "bold": true}}
summon minecraft:text_display ~24 ~2.6 ~28 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Rastros, Asas e Auras", "color": "aqua", "bold": true}}
summon minecraft:text_display ~-24 ~2.6 ~28 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Evolução", "color": "aqua", "bold": true}}
summon minecraft:text_display ~8 ~2.6 ~80 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "Pedra de Viagem", "color": "aqua", "bold": true}}
summon minecraft:text_display ~-8 ~2.6 ~80 {"Tags": ["eld_texto"], "billboard": "center", "text": {"text": "A História", "color": "aqua", "bold": true}}
say Pronto: o Lobby.
schedule function eldravar:zonas/duelo 1s
forceload remove ~-112 ~-112 ~0 ~0
forceload remove ~-112 ~1 ~0 ~112
forceload remove ~1 ~-112 ~112 ~0
forceload remove ~1 ~1 ~112 ~112
