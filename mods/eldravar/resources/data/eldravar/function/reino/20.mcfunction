fill ~-18 ~-12 ~-32 ~13 ~19 ~-1 minecraft:air
fill ~-18 ~20 ~-32 ~13 ~51 ~-1 minecraft:air
fill ~-18 ~52 ~-32 ~13 ~83 ~-1 minecraft:air
fill ~-18 ~-52 ~-32 ~13 ~-27 ~-1 minecraft:stone replace minecraft:water
place template minecraft:eldravar/20 ~-18 ~-26 ~-32
execute if block ~13 ~66 ~-19 minecraft:blue_concrete_stairs run scoreboard players add #pedacos eld 1
