fill ~54 ~-12 ~54 ~85 ~19 ~85 minecraft:air
fill ~54 ~20 ~54 ~85 ~51 ~85 minecraft:air
fill ~54 ~52 ~54 ~85 ~83 ~85 minecraft:air
fill ~54 ~-52 ~54 ~85 ~-27 ~85 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/78 ~54 ~-26 ~54
execute if block ~78 ~21 ~85 minecraft:chiseled_sandstone run scoreboard players add #pedacos_solmar eld 1
