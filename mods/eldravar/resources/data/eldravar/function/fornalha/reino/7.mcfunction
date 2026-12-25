fill ~-29 ~-54 ~-65 ~2 ~-23 ~-34 minecraft:air
fill ~-29 ~-22 ~-65 ~2 ~9 ~-34 minecraft:air
fill ~-29 ~10 ~-65 ~2 ~41 ~-34 minecraft:air
place template minecraft:eldravar/fornalha/7 ~-29 ~-54 ~-65
execute if block ~-8 ~34 ~-41 minecraft:blackstone run scoreboard players add #pedacos_fornalha eld 1
