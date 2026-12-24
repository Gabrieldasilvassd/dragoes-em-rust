fill ~-82 ~-12 ~128 ~-51 ~19 ~159 minecraft:air
fill ~-82 ~20 ~128 ~-51 ~51 ~159 minecraft:air
fill ~-82 ~52 ~128 ~-51 ~83 ~159 minecraft:air
fill ~-82 ~-52 ~128 ~-51 ~-27 ~159 minecraft:stone replace minecraft:water
place template minecraft:eldravar/66 ~-82 ~-26 ~128
execute if block ~-51 ~20 ~159 minecraft:red_nether_brick_stairs run scoreboard players add #pedacos eld 1
