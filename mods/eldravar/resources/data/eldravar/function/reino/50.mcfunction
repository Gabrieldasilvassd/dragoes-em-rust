fill ~14 ~-12 ~64 ~45 ~19 ~95 minecraft:air
fill ~14 ~20 ~64 ~45 ~51 ~95 minecraft:air
fill ~14 ~52 ~64 ~45 ~83 ~95 minecraft:air
fill ~14 ~-52 ~64 ~45 ~-27 ~95 minecraft:stone replace minecraft:water
place template minecraft:eldravar/50 ~14 ~-26 ~64
execute if block ~45 ~7 ~82 minecraft:bricks run scoreboard players add #pedacos eld 1
