kill @e[type=minecraft:marker,tag=eld_centro_masmorra]
scoreboard players set #pedacos_masmorra eld 0
execute align xyz positioned ~0.5 ~ ~0.5 run summon minecraft:marker ~ 215 ~ {Tags:["eld_centro_masmorra"]}
say Erguendo a Masmorra. Leva cerca de um minuto.
schedule function eldravar:masmorra/tentar/0 100t
schedule function eldravar:masmorra/tentar/1 106t
schedule function eldravar:masmorra/tentar/2 112t
schedule function eldravar:masmorra/tentar/3 118t
schedule function eldravar:masmorra/tentar/4 124t
schedule function eldravar:masmorra/tentar/5 130t
schedule function eldravar:masmorra/tentar/6 136t
schedule function eldravar:masmorra/tentar/7 142t
schedule function eldravar:masmorra/tentar/8 148t
schedule function eldravar:masmorra/tentar/9 154t
schedule function eldravar:masmorra/tentar/10 160t
schedule function eldravar:masmorra/tentar/11 166t
schedule function eldravar:masmorra/tentar/12 172t
schedule function eldravar:masmorra/tentar/13 178t
schedule function eldravar:masmorra/tentar/14 184t
schedule function eldravar:masmorra/tentar/15 190t
schedule function eldravar:masmorra/tentar/16 196t
schedule function eldravar:masmorra/tentar/17 202t
schedule function eldravar:masmorra/tentar/18 208t
schedule function eldravar:masmorra/tentar/19 214t
schedule function eldravar:masmorra/tentar/20 220t
schedule function eldravar:masmorra/tentar/21 226t
schedule function eldravar:masmorra/tentar/22 232t
schedule function eldravar:masmorra/tentar/23 238t
schedule function eldravar:masmorra/tentar/24 244t
schedule function eldravar:masmorra/conferir 250t
