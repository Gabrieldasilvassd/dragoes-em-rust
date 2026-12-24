fill ~-42 ~-12 ~-170 ~-11 ~19 ~-139 minecraft:air
fill ~-42 ~20 ~-170 ~-11 ~51 ~-139 minecraft:air
fill ~-42 ~52 ~-170 ~-11 ~83 ~-139 minecraft:air
place template minecraft:eldravar/solmar/2 ~-42 ~-26 ~-170
execute if block ~-11 ~0 ~-139 minecraft:grass_block run scoreboard players add #pedacos_solmar eld 1
