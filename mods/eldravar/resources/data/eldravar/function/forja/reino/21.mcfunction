fill ~-46 ~-12 ~-14 ~-15 ~19 ~17 minecraft:air
fill ~-46 ~20 ~-14 ~-15 ~51 ~17 minecraft:air
fill ~-46 ~52 ~-14 ~-15 ~83 ~17 minecraft:air
fill ~-46 ~84 ~-14 ~-15 ~115 ~17 minecraft:air
fill ~-46 ~116 ~-14 ~-15 ~147 ~17 minecraft:air
fill ~-46 ~148 ~-14 ~-15 ~150 ~17 minecraft:air
fill ~-46 ~-56 ~-14 ~-15 ~-31 ~17 minecraft:stone replace minecraft:water
place template minecraft:eldravar/forja/21 ~-46 ~-30 ~-14
execute if block ~-30 ~235 ~17 minecraft:cracked_polished_blackstone_bricks run scoreboard players add #pedacos_forja eld 1
