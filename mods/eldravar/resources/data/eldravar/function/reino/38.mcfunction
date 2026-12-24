fill ~-50 ~-12 ~32 ~-19 ~19 ~63 minecraft:air
fill ~-50 ~20 ~32 ~-19 ~51 ~63 minecraft:air
fill ~-50 ~52 ~32 ~-19 ~83 ~63 minecraft:air
fill ~-50 ~-52 ~32 ~-19 ~-27 ~63 minecraft:stone replace minecraft:water
place template minecraft:eldravar/38 ~-50 ~-26 ~32
execute if block ~-29 ~34 ~32 minecraft:blue_concrete_slab run scoreboard players add #pedacos eld 1
