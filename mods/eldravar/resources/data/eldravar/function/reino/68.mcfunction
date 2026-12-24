fill ~-18 ~-12 ~128 ~13 ~19 ~159 minecraft:air
fill ~-18 ~20 ~128 ~13 ~51 ~159 minecraft:air
fill ~-18 ~52 ~128 ~13 ~83 ~159 minecraft:air
fill ~-18 ~-52 ~128 ~13 ~-27 ~159 minecraft:stone replace minecraft:water
place template minecraft:eldravar/68 ~-18 ~-26 ~128
execute if block ~-14 ~7 ~148 minecraft:bricks run scoreboard players add #pedacos eld 1
