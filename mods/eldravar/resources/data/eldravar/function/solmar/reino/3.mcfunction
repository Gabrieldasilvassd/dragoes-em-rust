fill ~-10 ~-12 ~-170 ~21 ~19 ~-139 minecraft:air
fill ~-10 ~20 ~-170 ~21 ~51 ~-139 minecraft:air
fill ~-10 ~52 ~-170 ~21 ~83 ~-139 minecraft:air
place template minecraft:eldravar/solmar/3 ~-10 ~-26 ~-170
execute if block ~-10 ~0 ~-139 minecraft:grass_block run scoreboard players add #pedacos_solmar eld 1
