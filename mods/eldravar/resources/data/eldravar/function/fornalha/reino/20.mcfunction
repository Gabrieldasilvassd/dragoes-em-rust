fill ~3 ~-54 ~-1 ~34 ~-23 ~30 minecraft:air
fill ~3 ~-22 ~-1 ~34 ~9 ~30 minecraft:air
fill ~3 ~10 ~-1 ~34 ~41 ~30 minecraft:air
place template minecraft:eldravar/fornalha/20 ~3 ~-54 ~-1
execute if block ~30 ~5 ~5 minecraft:nether_brick_fence run scoreboard players add #pedacos_fornalha eld 1
