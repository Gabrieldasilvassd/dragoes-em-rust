fill ~54 ~-12 ~-74 ~85 ~19 ~-43 minecraft:air
fill ~54 ~20 ~-74 ~85 ~51 ~-43 minecraft:air
fill ~54 ~52 ~-74 ~85 ~83 ~-43 minecraft:air
fill ~54 ~-52 ~-74 ~85 ~-27 ~-43 minecraft:stone replace minecraft:water
place template minecraft:eldravar/norvendal/34 ~54 ~-26 ~-74
execute if block ~83 ~17 ~-43 minecraft:dark_oak_planks run scoreboard players add #pedacos_norvendal eld 1
