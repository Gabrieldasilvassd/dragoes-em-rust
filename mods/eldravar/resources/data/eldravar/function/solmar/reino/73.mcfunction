fill ~-106 ~-12 ~54 ~-75 ~19 ~85 minecraft:air
fill ~-106 ~20 ~54 ~-75 ~51 ~85 minecraft:air
fill ~-106 ~52 ~54 ~-75 ~83 ~85 minecraft:air
fill ~-106 ~-52 ~54 ~-75 ~-27 ~85 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/73 ~-106 ~-26 ~54
execute if block ~-78 ~21 ~85 minecraft:chiseled_sandstone run scoreboard players add #pedacos_solmar eld 1
