fill ~-74 ~-12 ~-10 ~-43 ~19 ~21 minecraft:air
fill ~-74 ~20 ~-10 ~-43 ~51 ~21 minecraft:air
fill ~-74 ~52 ~-10 ~-43 ~83 ~21 minecraft:air
fill ~-74 ~-52 ~-10 ~-43 ~-27 ~21 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/52 ~-74 ~-26 ~-10
execute if block ~-71 ~15 ~10 minecraft:brick_stairs run scoreboard players add #pedacos_solmar eld 1
