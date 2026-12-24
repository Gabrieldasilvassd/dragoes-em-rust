fill ~-82 ~-12 ~64 ~-51 ~19 ~95 minecraft:air
fill ~-82 ~20 ~64 ~-51 ~51 ~95 minecraft:air
fill ~-82 ~52 ~64 ~-51 ~83 ~95 minecraft:air
fill ~-82 ~-52 ~64 ~-51 ~-27 ~95 minecraft:stone replace minecraft:water
place template minecraft:eldravar/47 ~-82 ~-26 ~64
execute if block ~-51 ~1 ~95 minecraft:dark_oak_planks run scoreboard players add #pedacos eld 1
