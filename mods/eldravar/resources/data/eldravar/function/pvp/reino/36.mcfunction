fill ~3 ~-47 ~95 ~34 ~-16 ~126 minecraft:air
fill ~3 ~-15 ~95 ~34 ~16 ~126 minecraft:air
fill ~3 ~17 ~95 ~34 ~48 ~126 minecraft:air
place template minecraft:eldravar/pvp/36 ~3 ~-47 ~95
execute if block ~8 ~1 ~95 minecraft:grass_block run scoreboard players add #pedacos_pvp eld 1
