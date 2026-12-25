kill @e[type=minecraft:marker,tag=eld_centro_duelo]
scoreboard players set #pedacos_duelo eld 0
execute align xyz positioned ~0.5 ~ ~0.5 run summon minecraft:marker ~ 215 ~ {Tags:["eld_centro_duelo"]}
say Erguendo a Arena de Duelo. Leva cerca de um minuto.
schedule function eldravar:duelo/tentar/0 100t
schedule function eldravar:duelo/tentar/1 106t
schedule function eldravar:duelo/tentar/2 112t
schedule function eldravar:duelo/tentar/3 118t
schedule function eldravar:duelo/tentar/4 124t
schedule function eldravar:duelo/tentar/5 130t
schedule function eldravar:duelo/tentar/6 136t
schedule function eldravar:duelo/tentar/7 142t
schedule function eldravar:duelo/tentar/8 148t
schedule function eldravar:duelo/tentar/9 154t
schedule function eldravar:duelo/tentar/10 160t
schedule function eldravar:duelo/tentar/11 166t
schedule function eldravar:duelo/tentar/12 172t
schedule function eldravar:duelo/tentar/13 178t
schedule function eldravar:duelo/tentar/14 184t
schedule function eldravar:duelo/tentar/15 190t
schedule function eldravar:duelo/conferir 196t
