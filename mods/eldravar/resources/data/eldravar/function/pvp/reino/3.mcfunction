fill ~3 ~-47 ~-97 ~34 ~-16 ~-66 minecraft:air
fill ~3 ~-15 ~-97 ~34 ~16 ~-66 minecraft:air
fill ~3 ~17 ~-97 ~34 ~48 ~-66 minecraft:air
place template minecraft:eldravar/pvp/3 ~3 ~-47 ~-97
execute if block ~10 ~6 ~-85 minecraft:grass_block run scoreboard players add #pedacos_pvp eld 1
