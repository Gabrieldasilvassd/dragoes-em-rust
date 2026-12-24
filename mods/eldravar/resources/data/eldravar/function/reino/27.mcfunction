fill ~-82 ~-12 ~0 ~-51 ~19 ~31 minecraft:air
fill ~-82 ~20 ~0 ~-51 ~51 ~31 minecraft:air
fill ~-82 ~52 ~0 ~-51 ~83 ~31 minecraft:air
fill ~-82 ~-52 ~0 ~-51 ~-27 ~31 minecraft:stone replace minecraft:water
place template minecraft:eldravar/27 ~-82 ~-26 ~0
execute if block ~-74 ~35 ~28 minecraft:stone run scoreboard players add #pedacos eld 1
