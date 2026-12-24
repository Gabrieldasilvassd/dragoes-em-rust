fill ~-170 ~-12 ~22 ~-139 ~19 ~53 minecraft:air
fill ~-170 ~20 ~22 ~-139 ~51 ~53 minecraft:air
fill ~-170 ~52 ~22 ~-139 ~83 ~53 minecraft:air
place template minecraft:eldravar/solmar/60 ~-170 ~-26 ~22
execute if block ~-139 ~-2 ~22 minecraft:grass_block run scoreboard players add #pedacos_solmar eld 1
