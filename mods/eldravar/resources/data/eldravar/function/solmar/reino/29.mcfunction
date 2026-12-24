fill ~-106 ~-12 ~-74 ~-75 ~19 ~-43 minecraft:air
fill ~-106 ~20 ~-74 ~-75 ~51 ~-43 minecraft:air
fill ~-106 ~52 ~-74 ~-75 ~83 ~-43 minecraft:air
fill ~-106 ~-52 ~-74 ~-75 ~-27 ~-43 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/29 ~-106 ~-26 ~-74
execute if block ~-88 ~15 ~-43 minecraft:brick_stairs run scoreboard players add #pedacos_solmar eld 1
