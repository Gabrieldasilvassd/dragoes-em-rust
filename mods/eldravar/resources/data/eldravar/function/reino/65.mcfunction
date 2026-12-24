fill ~-114 ~-12 ~128 ~-83 ~19 ~159 minecraft:air
fill ~-114 ~20 ~128 ~-83 ~51 ~159 minecraft:air
fill ~-114 ~52 ~128 ~-83 ~83 ~159 minecraft:air
fill ~-114 ~-52 ~128 ~-83 ~-27 ~159 minecraft:stone replace minecraft:water
place template minecraft:eldravar/65 ~-114 ~-26 ~128
execute if block ~-85 ~-10 ~128 minecraft:grass_block run scoreboard players add #pedacos eld 1
