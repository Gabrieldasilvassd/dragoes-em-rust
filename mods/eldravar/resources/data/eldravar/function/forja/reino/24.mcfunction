fill ~50 ~-12 ~-14 ~81 ~19 ~17 minecraft:air
fill ~50 ~20 ~-14 ~81 ~51 ~17 minecraft:air
fill ~50 ~52 ~-14 ~81 ~83 ~17 minecraft:air
fill ~50 ~84 ~-14 ~81 ~115 ~17 minecraft:air
fill ~50 ~116 ~-14 ~81 ~147 ~17 minecraft:air
fill ~50 ~148 ~-14 ~81 ~150 ~17 minecraft:air
fill ~50 ~-56 ~-14 ~81 ~-31 ~17 minecraft:stone replace minecraft:water
place template minecraft:eldravar/forja/24 ~50 ~-30 ~-14
execute if block ~50 ~218 ~5 minecraft:polished_blackstone_bricks run scoreboard players add #pedacos_forja eld 1
