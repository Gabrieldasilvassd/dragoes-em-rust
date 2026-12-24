fill ~-114 ~-12 ~-64 ~-83 ~19 ~-33 minecraft:air
fill ~-114 ~20 ~-64 ~-83 ~51 ~-33 minecraft:air
fill ~-114 ~52 ~-64 ~-83 ~83 ~-33 minecraft:air
fill ~-114 ~-52 ~-64 ~-83 ~-27 ~-33 minecraft:stone replace minecraft:water
place template minecraft:eldravar/8 ~-114 ~-26 ~-64
execute if block ~-83 ~-11 ~-33 minecraft:grass_block run scoreboard players add #pedacos eld 1
