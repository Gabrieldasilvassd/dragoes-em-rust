fill ~67 ~-47 ~-1 ~98 ~-16 ~30 minecraft:air
fill ~67 ~-15 ~-1 ~98 ~16 ~30 minecraft:air
fill ~67 ~17 ~-1 ~98 ~48 ~30 minecraft:air
place template minecraft:eldravar/pvp/22 ~67 ~-47 ~-1
execute if block ~82 ~5 ~29 minecraft:grass_block run scoreboard players add #pedacos_pvp eld 1
