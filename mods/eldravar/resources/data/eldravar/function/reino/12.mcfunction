fill ~14 ~-12 ~-64 ~45 ~19 ~-33 minecraft:air
fill ~14 ~20 ~-64 ~45 ~51 ~-33 minecraft:air
fill ~14 ~52 ~-64 ~45 ~83 ~-33 minecraft:air
fill ~14 ~-52 ~-64 ~45 ~-27 ~-33 minecraft:stone replace minecraft:water
place template minecraft:eldravar/12 ~14 ~-26 ~-64
execute if block ~30 ~31 ~-33 minecraft:blue_concrete_slab run scoreboard players add #pedacos eld 1
