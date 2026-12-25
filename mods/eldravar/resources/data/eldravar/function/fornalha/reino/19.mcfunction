fill ~-29 ~-54 ~-1 ~2 ~-23 ~30 minecraft:air
fill ~-29 ~-22 ~-1 ~2 ~9 ~30 minecraft:air
fill ~-29 ~10 ~-1 ~2 ~41 ~30 minecraft:air
place template minecraft:eldravar/fornalha/19 ~-29 ~-54 ~-1
execute if block ~-29 ~5 ~4 minecraft:nether_brick_fence run scoreboard players add #pedacos_fornalha eld 1
