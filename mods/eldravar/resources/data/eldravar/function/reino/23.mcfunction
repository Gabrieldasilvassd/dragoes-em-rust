fill ~78 ~-12 ~-32 ~109 ~19 ~-1 minecraft:air
fill ~78 ~20 ~-32 ~109 ~51 ~-1 minecraft:air
fill ~78 ~52 ~-32 ~109 ~83 ~-1 minecraft:air
fill ~78 ~-52 ~-32 ~109 ~-27 ~-1 minecraft:stone replace minecraft:water
place template minecraft:eldravar/23 ~78 ~-26 ~-32
execute if block ~107 ~-9 ~-1 minecraft:grass_block run scoreboard players add #pedacos eld 1
