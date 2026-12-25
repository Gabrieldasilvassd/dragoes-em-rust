fill ~-29 ~-47 ~-97 ~2 ~-16 ~-66 minecraft:air
fill ~-29 ~-15 ~-97 ~2 ~16 ~-66 minecraft:air
fill ~-29 ~17 ~-97 ~2 ~48 ~-66 minecraft:air
place template minecraft:eldravar/pvp/2 ~-29 ~-47 ~-97
execute if block ~-25 ~5 ~-79 minecraft:grass_block run scoreboard players add #pedacos_pvp eld 1
