fill ~22 ~-12 ~-106 ~53 ~19 ~-75 minecraft:air
fill ~22 ~20 ~-106 ~53 ~51 ~-75 minecraft:air
fill ~22 ~52 ~-106 ~53 ~83 ~-75 minecraft:air
fill ~22 ~-52 ~-106 ~53 ~-27 ~-75 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/22 ~22 ~-26 ~-106
execute if block ~23 ~60 ~-89 minecraft:chiseled_sandstone run scoreboard players add #pedacos_solmar eld 1
