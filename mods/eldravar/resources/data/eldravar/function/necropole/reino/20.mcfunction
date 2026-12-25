fill ~-78 ~-12 ~-14 ~-47 ~19 ~17 minecraft:air
fill ~-78 ~20 ~-14 ~-47 ~51 ~17 minecraft:air
fill ~-78 ~52 ~-14 ~-47 ~83 ~17 minecraft:air
fill ~-78 ~84 ~-14 ~-47 ~115 ~17 minecraft:air
fill ~-78 ~116 ~-14 ~-47 ~147 ~17 minecraft:air
fill ~-78 ~148 ~-14 ~-47 ~150 ~17 minecraft:air
fill ~-78 ~-56 ~-14 ~-47 ~-31 ~17 minecraft:stone replace minecraft:water
place template minecraft:eldravar/necropole/20 ~-78 ~-30 ~-14
execute if block ~-56 ~227 ~8 minecraft:warped_planks run scoreboard players add #pedacos_necropole eld 1
