fill ~-106 ~-12 ~-10 ~-75 ~19 ~21 minecraft:air
fill ~-106 ~20 ~-10 ~-75 ~51 ~21 minecraft:air
fill ~-106 ~52 ~-10 ~-75 ~83 ~21 minecraft:air
fill ~-106 ~-52 ~-10 ~-75 ~-27 ~21 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/51 ~-106 ~-26 ~-10
execute if block ~-75 ~15 ~10 minecraft:brick_stairs run scoreboard players add #pedacos_solmar eld 1
