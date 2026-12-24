scoreboard players set #t_altar eld 12000
effect give @a[distance=..14] minecraft:resistance 120 0
effect give @a[distance=..14] minecraft:slow_falling 60 0
particle minecraft:electric_spark ~ ~2 ~ 3 2 3 0.2 200
playsound minecraft:entity.lightning_bolt.thunder master @a[distance=..120] ~ ~ ~ 2 1
title @a[distance=..60] title {"text":"A tempestade responde","color":"aqua"}
execute unless entity @e[type=trovaal:trovaal,distance=..80] positioned ~ ~3 ~-6 run trovaal criar aqui
tellraw @a[distance=..60] {"text": "Um Trovaal ouviu o chamado. Ofereça bagas luminosas para conquistar a confiança dele.", "color": "aqua"}
