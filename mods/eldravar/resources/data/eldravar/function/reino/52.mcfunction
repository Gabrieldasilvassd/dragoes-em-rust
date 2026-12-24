fill ~78 ~-12 ~64 ~109 ~19 ~95 minecraft:air
fill ~78 ~20 ~64 ~109 ~51 ~95 minecraft:air
fill ~78 ~52 ~64 ~109 ~83 ~95 minecraft:air
fill ~78 ~-52 ~64 ~109 ~-27 ~95 minecraft:stone replace minecraft:water
place template minecraft:eldravar/52 ~78 ~-26 ~64
execute if block ~85 ~2 ~90 minecraft:stone_bricks run scoreboard players add #pedacos eld 1
