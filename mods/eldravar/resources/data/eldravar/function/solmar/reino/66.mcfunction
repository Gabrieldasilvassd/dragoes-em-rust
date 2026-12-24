fill ~22 ~-12 ~22 ~53 ~19 ~53 minecraft:air
fill ~22 ~20 ~22 ~53 ~51 ~53 minecraft:air
fill ~22 ~52 ~22 ~53 ~83 ~53 minecraft:air
fill ~22 ~-52 ~22 ~53 ~-27 ~53 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/66 ~22 ~-26 ~22
execute if block ~38 ~18 ~34 minecraft:cut_sandstone run scoreboard players add #pedacos_solmar eld 1
