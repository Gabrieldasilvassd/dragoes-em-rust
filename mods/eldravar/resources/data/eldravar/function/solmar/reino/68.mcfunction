fill ~86 ~-12 ~22 ~117 ~19 ~53 minecraft:air
fill ~86 ~20 ~22 ~117 ~51 ~53 minecraft:air
fill ~86 ~52 ~22 ~117 ~83 ~53 minecraft:air
fill ~86 ~-52 ~22 ~117 ~-27 ~53 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/68 ~86 ~-26 ~22
execute if block ~117 ~24 ~36 minecraft:chiseled_sandstone run scoreboard players add #pedacos_solmar eld 1
