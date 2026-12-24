fill ~-10 ~-12 ~-106 ~21 ~19 ~-75 minecraft:air
fill ~-10 ~20 ~-106 ~21 ~51 ~-75 minecraft:air
fill ~-10 ~52 ~-106 ~21 ~83 ~-75 minecraft:air
fill ~-10 ~-52 ~-106 ~21 ~-27 ~-75 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/21 ~-10 ~-26 ~-106
execute if block ~21 ~60 ~-89 minecraft:chiseled_sandstone run scoreboard players add #pedacos_solmar eld 1
