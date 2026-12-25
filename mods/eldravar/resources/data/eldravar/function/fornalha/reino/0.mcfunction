fill ~-93 ~-54 ~-97 ~-62 ~-23 ~-66 minecraft:air
fill ~-93 ~-22 ~-97 ~-62 ~9 ~-66 minecraft:air
fill ~-93 ~10 ~-97 ~-62 ~41 ~-66 minecraft:air
place template minecraft:eldravar/fornalha/0 ~-93 ~-54 ~-97
execute if block ~-62 ~1 ~-69 minecraft:blackstone run scoreboard players add #pedacos_fornalha eld 1
