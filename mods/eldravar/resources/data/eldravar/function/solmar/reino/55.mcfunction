fill ~22 ~-12 ~-10 ~53 ~19 ~21 minecraft:air
fill ~22 ~20 ~-10 ~53 ~51 ~21 minecraft:air
fill ~22 ~52 ~-10 ~53 ~83 ~21 minecraft:air
fill ~22 ~-52 ~-10 ~53 ~-27 ~21 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/55 ~22 ~-26 ~-10
execute if block ~52 ~15 ~10 minecraft:brick_stairs run scoreboard players add #pedacos_solmar eld 1
