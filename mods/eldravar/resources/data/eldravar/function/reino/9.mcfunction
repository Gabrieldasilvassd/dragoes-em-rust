fill ~-82 ~-12 ~-64 ~-51 ~19 ~-33 minecraft:air
fill ~-82 ~20 ~-64 ~-51 ~51 ~-33 minecraft:air
fill ~-82 ~52 ~-64 ~-51 ~83 ~-33 minecraft:air
fill ~-82 ~-52 ~-64 ~-51 ~-27 ~-33 minecraft:stone replace minecraft:water
place template minecraft:eldravar/9 ~-82 ~-26 ~-64
execute if block ~-51 ~-8 ~-51 minecraft:grass_block run scoreboard players add #pedacos eld 1
