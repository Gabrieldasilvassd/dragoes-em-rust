fill ~46 ~-12 ~64 ~77 ~19 ~95 minecraft:air
fill ~46 ~20 ~64 ~77 ~51 ~95 minecraft:air
fill ~46 ~52 ~64 ~77 ~83 ~95 minecraft:air
fill ~46 ~-52 ~64 ~77 ~-27 ~95 minecraft:stone replace minecraft:water
place template minecraft:eldravar/51 ~46 ~-26 ~64
execute if block ~46 ~7 ~82 minecraft:bricks run scoreboard players add #pedacos eld 1
