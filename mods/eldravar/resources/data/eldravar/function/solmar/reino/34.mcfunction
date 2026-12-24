fill ~54 ~-12 ~-74 ~85 ~19 ~-43 minecraft:air
fill ~54 ~20 ~-74 ~85 ~51 ~-43 minecraft:air
fill ~54 ~52 ~-74 ~85 ~83 ~-43 minecraft:air
fill ~54 ~-52 ~-74 ~85 ~-27 ~-43 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/34 ~54 ~-26 ~-74
execute if block ~83 ~15 ~-43 minecraft:brick_slab run scoreboard players add #pedacos_solmar eld 1
