fill ~3 ~-54 ~-97 ~34 ~-23 ~-66 minecraft:air
fill ~3 ~-22 ~-97 ~34 ~9 ~-66 minecraft:air
fill ~3 ~10 ~-97 ~34 ~41 ~-66 minecraft:air
place template minecraft:eldravar/fornalha/3 ~3 ~-54 ~-97
execute if block ~3 ~21 ~-66 minecraft:blackstone run scoreboard players add #pedacos_fornalha eld 1
