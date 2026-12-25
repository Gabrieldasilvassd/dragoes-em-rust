fill ~-61 ~-47 ~-97 ~-30 ~-16 ~-66 minecraft:air
fill ~-61 ~-15 ~-97 ~-30 ~16 ~-66 minecraft:air
fill ~-61 ~17 ~-97 ~-30 ~48 ~-66 minecraft:air
place template minecraft:eldravar/pvp/1 ~-61 ~-47 ~-97
execute if block ~-33 ~5 ~-80 minecraft:grass_block run scoreboard players add #pedacos_pvp eld 1
