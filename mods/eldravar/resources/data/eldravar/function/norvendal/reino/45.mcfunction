fill ~54 ~-12 ~-42 ~85 ~19 ~-11 minecraft:air
fill ~54 ~20 ~-42 ~85 ~51 ~-11 minecraft:air
fill ~54 ~52 ~-42 ~85 ~83 ~-11 minecraft:air
fill ~54 ~-52 ~-42 ~85 ~-27 ~-11 minecraft:stone replace minecraft:water
place template minecraft:eldravar/norvendal/45 ~54 ~-26 ~-42
execute if block ~54 ~35 ~-31 minecraft:blue_concrete_stairs run scoreboard players add #pedacos_norvendal eld 1
