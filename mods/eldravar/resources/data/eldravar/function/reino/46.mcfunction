fill ~-114 ~-12 ~64 ~-83 ~19 ~95 minecraft:air
fill ~-114 ~20 ~64 ~-83 ~51 ~95 minecraft:air
fill ~-114 ~52 ~64 ~-83 ~83 ~95 minecraft:air
fill ~-114 ~-52 ~64 ~-83 ~-27 ~95 minecraft:stone replace minecraft:water
place template minecraft:eldravar/46 ~-114 ~-26 ~64
execute if block ~-91 ~-3 ~64 minecraft:grass_block run scoreboard players add #pedacos eld 1
