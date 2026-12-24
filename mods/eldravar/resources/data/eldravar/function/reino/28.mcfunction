fill ~-50 ~-12 ~0 ~-19 ~19 ~31 minecraft:air
fill ~-50 ~20 ~0 ~-19 ~51 ~31 minecraft:air
fill ~-50 ~52 ~0 ~-19 ~83 ~31 minecraft:air
fill ~-50 ~-52 ~0 ~-19 ~-27 ~31 minecraft:stone replace minecraft:water
place template minecraft:eldravar/28 ~-50 ~-26 ~0
execute if block ~-30 ~38 ~30 minecraft:blue_concrete run scoreboard players add #pedacos eld 1
