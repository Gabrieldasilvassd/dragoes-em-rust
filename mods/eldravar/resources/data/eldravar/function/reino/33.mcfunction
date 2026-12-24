fill ~110 ~-12 ~0 ~141 ~19 ~31 minecraft:air
fill ~110 ~20 ~0 ~141 ~51 ~31 minecraft:air
fill ~110 ~52 ~0 ~141 ~83 ~31 minecraft:air
place template minecraft:eldravar/33 ~110 ~-26 ~0
execute if block ~110 ~-9 ~20 minecraft:grass_block run scoreboard players add #pedacos eld 1
