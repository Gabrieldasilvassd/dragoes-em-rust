fill ~-114 ~-12 ~-32 ~-83 ~19 ~-1 minecraft:air
fill ~-114 ~20 ~-32 ~-83 ~51 ~-1 minecraft:air
fill ~-114 ~52 ~-32 ~-83 ~83 ~-1 minecraft:air
fill ~-114 ~-52 ~-32 ~-83 ~-27 ~-1 minecraft:stone replace minecraft:water
place template minecraft:eldravar/17 ~-114 ~-26 ~-32
execute if block ~-84 ~25 ~-1 minecraft:stone run scoreboard players add #pedacos eld 1
