fill ~-50 ~-12 ~-32 ~-19 ~19 ~-1 minecraft:air
fill ~-50 ~20 ~-32 ~-19 ~51 ~-1 minecraft:air
fill ~-50 ~52 ~-32 ~-19 ~83 ~-1 minecraft:air
fill ~-50 ~-52 ~-32 ~-19 ~-27 ~-1 minecraft:stone replace minecraft:water
place template minecraft:eldravar/19 ~-50 ~-26 ~-32
execute if block ~-30 ~38 ~-30 minecraft:blue_concrete run scoreboard players add #pedacos eld 1
