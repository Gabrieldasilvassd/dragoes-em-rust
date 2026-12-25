fill ~-78 ~-12 ~-14 ~-47 ~19 ~17 minecraft:air
fill ~-78 ~20 ~-14 ~-47 ~51 ~17 minecraft:air
fill ~-78 ~52 ~-14 ~-47 ~83 ~17 minecraft:air
fill ~-78 ~84 ~-14 ~-47 ~115 ~17 minecraft:air
fill ~-78 ~116 ~-14 ~-47 ~147 ~17 minecraft:air
fill ~-78 ~148 ~-14 ~-47 ~150 ~17 minecraft:air
fill ~-78 ~-56 ~-14 ~-47 ~-31 ~17 minecraft:stone replace minecraft:water
place template minecraft:eldravar/forja/20 ~-78 ~-30 ~-14
execute if block ~-47 ~219 ~14 minecraft:cracked_polished_blackstone_bricks run scoreboard players add #pedacos_forja eld 1
