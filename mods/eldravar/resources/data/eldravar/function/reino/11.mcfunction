fill ~-18 ~-12 ~-64 ~13 ~19 ~-33 minecraft:air
fill ~-18 ~20 ~-64 ~13 ~51 ~-33 minecraft:air
fill ~-18 ~52 ~-64 ~13 ~83 ~-33 minecraft:air
fill ~-18 ~-52 ~-64 ~13 ~-27 ~-33 minecraft:stone replace minecraft:water
place template minecraft:eldravar/11 ~-18 ~-26 ~-64
execute if block ~13 ~0 ~-33 minecraft:grass_block run scoreboard players add #pedacos eld 1
