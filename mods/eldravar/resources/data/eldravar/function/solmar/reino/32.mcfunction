fill ~-10 ~-12 ~-74 ~21 ~19 ~-43 minecraft:air
fill ~-10 ~20 ~-74 ~21 ~51 ~-43 minecraft:air
fill ~-10 ~52 ~-74 ~21 ~83 ~-43 minecraft:air
fill ~-10 ~-52 ~-74 ~21 ~-27 ~-43 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/32 ~-10 ~-26 ~-74
execute if block ~13 ~47 ~-73 minecraft:chiseled_sandstone run scoreboard players add #pedacos_solmar eld 1
