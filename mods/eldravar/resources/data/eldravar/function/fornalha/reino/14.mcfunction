fill ~3 ~-54 ~-33 ~34 ~-23 ~-2 minecraft:air
fill ~3 ~-22 ~-33 ~34 ~9 ~-2 minecraft:air
fill ~3 ~10 ~-33 ~34 ~41 ~-2 minecraft:air
place template minecraft:eldravar/fornalha/14 ~3 ~-54 ~-33
execute if block ~4 ~16 ~-33 minecraft:blackstone run scoreboard players add #pedacos_fornalha eld 1
