fill ~-50 ~-12 ~128 ~-19 ~19 ~159 minecraft:air
fill ~-50 ~20 ~128 ~-19 ~51 ~159 minecraft:air
fill ~-50 ~52 ~128 ~-19 ~83 ~159 minecraft:air
fill ~-50 ~-52 ~128 ~-19 ~-27 ~159 minecraft:stone replace minecraft:water
place template minecraft:eldravar/67 ~-50 ~-26 ~128
execute if block ~-48 ~20 ~159 minecraft:red_nether_brick_stairs run scoreboard players add #pedacos eld 1
