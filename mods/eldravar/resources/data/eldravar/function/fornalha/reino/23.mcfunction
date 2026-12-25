fill ~-93 ~-54 ~31 ~-62 ~-23 ~62 minecraft:air
fill ~-93 ~-22 ~31 ~-62 ~9 ~62 minecraft:air
fill ~-93 ~10 ~31 ~-62 ~41 ~62 minecraft:air
place template minecraft:eldravar/fornalha/23 ~-93 ~-54 ~31
execute if block ~-62 ~22 ~38 minecraft:red_nether_brick_slab run scoreboard players add #pedacos_fornalha eld 1
