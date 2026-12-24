fill ~-42 ~-12 ~54 ~-11 ~19 ~85 minecraft:air
fill ~-42 ~20 ~54 ~-11 ~51 ~85 minecraft:air
fill ~-42 ~52 ~54 ~-11 ~83 ~85 minecraft:air
fill ~-42 ~-52 ~54 ~-11 ~-27 ~85 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/75 ~-42 ~-26 ~54
execute if block ~-16 ~6 ~54 minecraft:sandstone run scoreboard players add #pedacos_solmar eld 1
