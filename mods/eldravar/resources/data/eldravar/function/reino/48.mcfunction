fill ~-50 ~-12 ~64 ~-19 ~19 ~95 minecraft:air
fill ~-50 ~20 ~64 ~-19 ~51 ~95 minecraft:air
fill ~-50 ~52 ~64 ~-19 ~83 ~95 minecraft:air
fill ~-50 ~-52 ~64 ~-19 ~-27 ~95 minecraft:stone replace minecraft:water
place template minecraft:eldravar/48 ~-50 ~-26 ~64
execute if block ~-19 ~9 ~84 minecraft:bricks run scoreboard players add #pedacos eld 1
