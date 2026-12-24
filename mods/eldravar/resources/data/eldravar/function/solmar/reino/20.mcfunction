fill ~-42 ~-12 ~-106 ~-11 ~19 ~-75 minecraft:air
fill ~-42 ~20 ~-106 ~-11 ~51 ~-75 minecraft:air
fill ~-42 ~52 ~-106 ~-11 ~83 ~-75 minecraft:air
fill ~-42 ~-52 ~-106 ~-11 ~-27 ~-75 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/20 ~-42 ~-26 ~-106
execute if block ~-19 ~60 ~-89 minecraft:chiseled_sandstone run scoreboard players add #pedacos_solmar eld 1
