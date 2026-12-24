fill ~-42 ~-12 ~-74 ~-11 ~19 ~-43 minecraft:air
fill ~-42 ~20 ~-74 ~-11 ~51 ~-43 minecraft:air
fill ~-42 ~52 ~-74 ~-11 ~83 ~-43 minecraft:air
fill ~-42 ~-52 ~-74 ~-11 ~-27 ~-43 minecraft:stone replace minecraft:water
place template minecraft:eldravar/norvendal/31 ~-42 ~-26 ~-74
execute if block ~-11 ~54 ~-73 minecraft:polished_andesite run scoreboard players add #pedacos_norvendal eld 1
