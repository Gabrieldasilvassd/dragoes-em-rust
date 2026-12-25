fill ~-29 ~-54 ~-33 ~2 ~-23 ~-2 minecraft:air
fill ~-29 ~-22 ~-33 ~2 ~9 ~-2 minecraft:air
fill ~-29 ~10 ~-33 ~2 ~41 ~-2 minecraft:air
place template minecraft:eldravar/fornalha/13 ~-29 ~-54 ~-33
execute if block ~-2 ~21 ~-33 minecraft:blackstone run scoreboard players add #pedacos_fornalha eld 1
