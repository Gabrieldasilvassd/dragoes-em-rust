fill ~3 ~-54 ~-65 ~34 ~-23 ~-34 minecraft:air
fill ~3 ~-22 ~-65 ~34 ~9 ~-34 minecraft:air
fill ~3 ~10 ~-65 ~34 ~41 ~-34 minecraft:air
place template minecraft:eldravar/fornalha/8 ~3 ~-54 ~-65
execute if block ~3 ~34 ~-42 minecraft:blackstone run scoreboard players add #pedacos_fornalha eld 1
