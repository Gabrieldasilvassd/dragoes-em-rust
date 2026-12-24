fill ~-18 ~-12 ~64 ~13 ~19 ~95 minecraft:air
fill ~-18 ~20 ~64 ~13 ~51 ~95 minecraft:air
fill ~-18 ~52 ~64 ~13 ~83 ~95 minecraft:air
fill ~-18 ~-52 ~64 ~13 ~-27 ~95 minecraft:stone replace minecraft:water
place template minecraft:eldravar/49 ~-18 ~-26 ~64
execute if block ~-18 ~9 ~84 minecraft:bricks run scoreboard players add #pedacos eld 1
