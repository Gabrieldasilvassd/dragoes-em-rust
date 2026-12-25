fill ~50 ~-12 ~-46 ~81 ~19 ~-15 minecraft:air
fill ~50 ~20 ~-46 ~81 ~51 ~-15 minecraft:air
fill ~50 ~52 ~-46 ~81 ~83 ~-15 minecraft:air
fill ~50 ~84 ~-46 ~81 ~115 ~-15 minecraft:air
fill ~50 ~116 ~-46 ~81 ~147 ~-15 minecraft:air
fill ~50 ~148 ~-46 ~81 ~150 ~-15 minecraft:air
fill ~50 ~-56 ~-46 ~81 ~-31 ~-15 minecraft:stone replace minecraft:water
place template minecraft:eldravar/forja/17 ~50 ~-30 ~-46
execute if block ~50 ~216 ~-15 minecraft:cracked_polished_blackstone_bricks run scoreboard players add #pedacos_forja eld 1
