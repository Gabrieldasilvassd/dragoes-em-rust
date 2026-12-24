fill ~46 ~-12 ~-32 ~77 ~19 ~-1 minecraft:air
fill ~46 ~20 ~-32 ~77 ~51 ~-1 minecraft:air
fill ~46 ~52 ~-32 ~77 ~83 ~-1 minecraft:air
fill ~46 ~-52 ~-32 ~77 ~-27 ~-1 minecraft:stone replace minecraft:water
place template minecraft:eldravar/22 ~46 ~-26 ~-32
execute if block ~47 ~-3 ~-1 minecraft:grass_block run scoreboard players add #pedacos eld 1
