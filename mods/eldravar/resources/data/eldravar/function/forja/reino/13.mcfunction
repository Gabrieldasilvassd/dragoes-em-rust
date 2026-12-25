fill ~-78 ~-12 ~-46 ~-47 ~19 ~-15 minecraft:air
fill ~-78 ~20 ~-46 ~-47 ~51 ~-15 minecraft:air
fill ~-78 ~52 ~-46 ~-47 ~83 ~-15 minecraft:air
fill ~-78 ~84 ~-46 ~-47 ~115 ~-15 minecraft:air
fill ~-78 ~116 ~-46 ~-47 ~147 ~-15 minecraft:air
fill ~-78 ~148 ~-46 ~-47 ~150 ~-15 minecraft:air
fill ~-78 ~-56 ~-46 ~-47 ~-31 ~-15 minecraft:stone replace minecraft:water
place template minecraft:eldravar/forja/13 ~-78 ~-30 ~-46
execute if block ~-47 ~218 ~-15 minecraft:cracked_polished_blackstone_bricks run scoreboard players add #pedacos_forja eld 1
