fill ~-106 ~-12 ~-42 ~-75 ~19 ~-11 minecraft:air
fill ~-106 ~20 ~-42 ~-75 ~51 ~-11 minecraft:air
fill ~-106 ~52 ~-42 ~-75 ~83 ~-11 minecraft:air
fill ~-106 ~-52 ~-42 ~-75 ~-27 ~-11 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/40 ~-106 ~-26 ~-42
execute if block ~-93 ~15 ~-21 minecraft:brick_stairs run scoreboard players add #pedacos_solmar eld 1
