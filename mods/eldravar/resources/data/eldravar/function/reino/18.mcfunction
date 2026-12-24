fill ~-82 ~-12 ~-32 ~-51 ~19 ~-1 minecraft:air
fill ~-82 ~20 ~-32 ~-51 ~51 ~-1 minecraft:air
fill ~-82 ~52 ~-32 ~-51 ~83 ~-1 minecraft:air
fill ~-82 ~-52 ~-32 ~-51 ~-27 ~-1 minecraft:stone replace minecraft:water
place template minecraft:eldravar/18 ~-82 ~-26 ~-32
execute if block ~-82 ~22 ~-1 minecraft:andesite run scoreboard players add #pedacos eld 1
