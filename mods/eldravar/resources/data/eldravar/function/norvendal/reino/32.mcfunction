fill ~-10 ~-12 ~-74 ~21 ~19 ~-43 minecraft:air
fill ~-10 ~20 ~-74 ~21 ~51 ~-43 minecraft:air
fill ~-10 ~52 ~-74 ~21 ~83 ~-43 minecraft:air
fill ~-10 ~-52 ~-74 ~21 ~-27 ~-43 minecraft:stone replace minecraft:water
place template minecraft:eldravar/norvendal/32 ~-10 ~-26 ~-74
execute if block ~21 ~54 ~-73 minecraft:polished_andesite run scoreboard players add #pedacos_norvendal eld 1
