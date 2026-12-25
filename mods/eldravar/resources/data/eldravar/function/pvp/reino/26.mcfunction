fill ~3 ~-47 ~31 ~34 ~-16 ~62 minecraft:air
fill ~3 ~-15 ~31 ~34 ~16 ~62 minecraft:air
fill ~3 ~17 ~31 ~34 ~48 ~62 minecraft:air
place template minecraft:eldravar/pvp/26 ~3 ~-47 ~31
execute if block ~11 ~5 ~55 minecraft:stone_brick_slab run scoreboard players add #pedacos_pvp eld 1
