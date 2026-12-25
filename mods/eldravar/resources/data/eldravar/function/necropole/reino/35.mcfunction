fill ~-46 ~-12 ~50 ~-15 ~19 ~81 minecraft:air
fill ~-46 ~20 ~50 ~-15 ~51 ~81 minecraft:air
fill ~-46 ~52 ~50 ~-15 ~83 ~81 minecraft:air
fill ~-46 ~84 ~50 ~-15 ~115 ~81 minecraft:air
fill ~-46 ~116 ~50 ~-15 ~147 ~81 minecraft:air
fill ~-46 ~148 ~50 ~-15 ~150 ~81 minecraft:air
fill ~-46 ~-56 ~50 ~-15 ~-31 ~81 minecraft:stone replace minecraft:water
place template minecraft:eldravar/necropole/35 ~-46 ~-30 ~50
execute if block ~-24 ~223 ~51 minecraft:warped_planks run scoreboard players add #pedacos_necropole eld 1
