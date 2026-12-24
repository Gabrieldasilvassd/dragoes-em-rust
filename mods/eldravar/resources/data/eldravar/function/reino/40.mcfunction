fill ~14 ~-12 ~32 ~45 ~19 ~63 minecraft:air
fill ~14 ~20 ~32 ~45 ~51 ~63 minecraft:air
fill ~14 ~52 ~32 ~45 ~83 ~63 minecraft:air
fill ~14 ~-52 ~32 ~45 ~-27 ~63 minecraft:stone replace minecraft:water
place template minecraft:eldravar/40 ~14 ~-26 ~32
execute if block ~31 ~34 ~32 minecraft:blue_concrete_slab run scoreboard players add #pedacos eld 1
