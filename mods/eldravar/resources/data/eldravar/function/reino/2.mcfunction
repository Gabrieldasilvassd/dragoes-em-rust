fill ~-50 ~-12 ~-96 ~-19 ~19 ~-65 minecraft:air
fill ~-50 ~20 ~-96 ~-19 ~51 ~-65 minecraft:air
fill ~-50 ~52 ~-96 ~-19 ~83 ~-65 minecraft:air
place template minecraft:eldravar/2 ~-50 ~-26 ~-96
execute if block ~-19 ~-10 ~-65 minecraft:grass_block run scoreboard players add #pedacos eld 1
