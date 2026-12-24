fill ~-106 ~-12 ~22 ~-75 ~19 ~53 minecraft:air
fill ~-106 ~20 ~22 ~-75 ~51 ~53 minecraft:air
fill ~-106 ~52 ~22 ~-75 ~83 ~53 minecraft:air
fill ~-106 ~-52 ~22 ~-75 ~-27 ~53 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/62 ~-106 ~-26 ~22
execute if block ~-90 ~15 ~48 minecraft:brick_stairs run scoreboard players add #pedacos_solmar eld 1
