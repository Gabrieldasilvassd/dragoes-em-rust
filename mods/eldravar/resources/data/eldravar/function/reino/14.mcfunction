fill ~78 ~-12 ~-64 ~109 ~19 ~-33 minecraft:air
fill ~78 ~20 ~-64 ~109 ~51 ~-33 minecraft:air
fill ~78 ~52 ~-64 ~109 ~83 ~-33 minecraft:air
fill ~78 ~-52 ~-64 ~109 ~-27 ~-33 minecraft:stone replace minecraft:water
place template minecraft:eldravar/14 ~78 ~-26 ~-64
execute if block ~78 ~-10 ~-33 minecraft:grass_block run scoreboard players add #pedacos eld 1
