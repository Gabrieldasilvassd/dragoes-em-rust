fill ~22 ~-12 ~54 ~53 ~19 ~85 minecraft:air
fill ~22 ~20 ~54 ~53 ~51 ~85 minecraft:air
fill ~22 ~52 ~54 ~53 ~83 ~85 minecraft:air
fill ~22 ~-52 ~54 ~53 ~-27 ~85 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/77 ~22 ~-26 ~54
execute if block ~53 ~15 ~85 minecraft:brick_slab run scoreboard players add #pedacos_solmar eld 1
