fill ~-61 ~-54 ~-65 ~-30 ~-23 ~-34 minecraft:air
fill ~-61 ~-22 ~-65 ~-30 ~9 ~-34 minecraft:air
fill ~-61 ~10 ~-65 ~-30 ~41 ~-34 minecraft:air
place template minecraft:eldravar/fornalha/6 ~-61 ~-54 ~-65
execute if block ~-30 ~9 ~-47 minecraft:blackstone run scoreboard players add #pedacos_fornalha eld 1
