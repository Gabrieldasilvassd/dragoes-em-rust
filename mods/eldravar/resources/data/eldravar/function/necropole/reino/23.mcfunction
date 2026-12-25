fill ~18 ~-12 ~-14 ~49 ~19 ~17 minecraft:air
fill ~18 ~20 ~-14 ~49 ~51 ~17 minecraft:air
fill ~18 ~52 ~-14 ~49 ~83 ~17 minecraft:air
fill ~18 ~84 ~-14 ~49 ~115 ~17 minecraft:air
fill ~18 ~116 ~-14 ~49 ~147 ~17 minecraft:air
fill ~18 ~148 ~-14 ~49 ~150 ~17 minecraft:air
fill ~18 ~-56 ~-14 ~49 ~-31 ~17 minecraft:stone replace minecraft:water
place template minecraft:eldravar/necropole/23 ~18 ~-30 ~-14
execute if block ~49 ~210 ~17 minecraft:cracked_deepslate_bricks run scoreboard players add #pedacos_necropole eld 1
