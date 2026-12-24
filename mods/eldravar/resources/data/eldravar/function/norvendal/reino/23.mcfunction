fill ~54 ~-12 ~-106 ~85 ~19 ~-75 minecraft:air
fill ~54 ~20 ~-106 ~85 ~51 ~-75 minecraft:air
fill ~54 ~52 ~-106 ~85 ~83 ~-75 minecraft:air
fill ~54 ~-52 ~-106 ~85 ~-27 ~-75 minecraft:stone replace minecraft:water
place template minecraft:eldravar/norvendal/23 ~54 ~-26 ~-106
execute if block ~54 ~35 ~-94 minecraft:blue_concrete_stairs run scoreboard players add #pedacos_norvendal eld 1
