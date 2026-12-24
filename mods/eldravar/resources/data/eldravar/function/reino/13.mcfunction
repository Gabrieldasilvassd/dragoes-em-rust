fill ~46 ~-12 ~-64 ~77 ~19 ~-33 minecraft:air
fill ~46 ~20 ~-64 ~77 ~51 ~-33 minecraft:air
fill ~46 ~52 ~-64 ~77 ~83 ~-33 minecraft:air
fill ~46 ~-52 ~-64 ~77 ~-27 ~-33 minecraft:stone replace minecraft:water
place template minecraft:eldravar/13 ~46 ~-26 ~-64
execute if block ~47 ~-8 ~-33 minecraft:grass_block run scoreboard players add #pedacos eld 1
