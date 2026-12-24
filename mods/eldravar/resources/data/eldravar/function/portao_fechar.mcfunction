scoreboard players set #t_portao eld 340
execute at @e[type=minecraft:marker,tag=eld_centro,limit=1] run fill ~-2 ~1 ~32 ~2 ~4 ~32 minecraft:iron_bars
tellraw @a[distance=..40] {"text": "O portão desceu. Ele sobe em 15 segundos.", "color": "yellow"}
playsound minecraft:block.chain.place master @a[distance=..40] ~ ~ ~ 2 1
schedule function eldravar:portao_abrir 15s
