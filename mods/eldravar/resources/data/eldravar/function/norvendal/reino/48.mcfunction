fill ~150 ~-12 ~-42 ~181 ~19 ~-11 minecraft:air
fill ~150 ~20 ~-42 ~181 ~51 ~-11 minecraft:air
fill ~150 ~52 ~-42 ~181 ~83 ~-11 minecraft:air
place template minecraft:eldravar/norvendal/48 ~150 ~-26 ~-42
execute if block ~150 ~-4 ~-42 minecraft:grass_block run scoreboard players add #pedacos_norvendal eld 1
