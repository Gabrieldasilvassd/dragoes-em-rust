fill ~35 ~-47 ~-97 ~66 ~-16 ~-66 minecraft:air
fill ~35 ~-15 ~-97 ~66 ~16 ~-66 minecraft:air
fill ~35 ~17 ~-97 ~66 ~48 ~-66 minecraft:air
place template minecraft:eldravar/pvp/4 ~35 ~-47 ~-97
execute if block ~56 ~5 ~-69 minecraft:grass_block run scoreboard players add #pedacos_pvp eld 1
