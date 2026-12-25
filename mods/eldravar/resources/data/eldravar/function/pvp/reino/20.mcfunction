fill ~3 ~-47 ~-1 ~34 ~-16 ~30 minecraft:air
fill ~3 ~-15 ~-1 ~34 ~16 ~30 minecraft:air
fill ~3 ~17 ~-1 ~34 ~48 ~30 minecraft:air
place template minecraft:eldravar/pvp/20 ~3 ~-47 ~-1
execute if block ~20 ~20 ~27 minecraft:stone_bricks run scoreboard players add #pedacos_pvp eld 1
