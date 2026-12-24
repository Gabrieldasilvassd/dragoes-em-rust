fill ~-10 ~-12 ~-42 ~21 ~19 ~-11 minecraft:air
fill ~-10 ~20 ~-42 ~21 ~51 ~-11 minecraft:air
fill ~-10 ~52 ~-42 ~21 ~83 ~-11 minecraft:air
fill ~-10 ~-52 ~-42 ~21 ~-27 ~-11 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/43 ~-10 ~-26 ~-42
execute if block ~14 ~29 ~-23 minecraft:chiseled_sandstone run scoreboard players add #pedacos_solmar eld 1
