fill ~-14 ~-12 ~50 ~17 ~19 ~81 minecraft:air
fill ~-14 ~20 ~50 ~17 ~51 ~81 minecraft:air
fill ~-14 ~52 ~50 ~17 ~83 ~81 minecraft:air
fill ~-14 ~84 ~50 ~17 ~115 ~81 minecraft:air
fill ~-14 ~116 ~50 ~17 ~147 ~81 minecraft:air
fill ~-14 ~148 ~50 ~17 ~150 ~81 minecraft:air
fill ~-14 ~-56 ~50 ~17 ~-31 ~81 minecraft:stone replace minecraft:water
place template minecraft:eldravar/necropole/36 ~-14 ~-30 ~50
execute if block ~-9 ~231 ~55 minecraft:warped_planks run scoreboard players add #pedacos_necropole eld 1
