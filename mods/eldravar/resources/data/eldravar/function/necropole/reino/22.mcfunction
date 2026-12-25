fill ~-14 ~-12 ~-14 ~17 ~19 ~17 minecraft:air
fill ~-14 ~20 ~-14 ~17 ~51 ~17 minecraft:air
fill ~-14 ~52 ~-14 ~17 ~83 ~17 minecraft:air
fill ~-14 ~84 ~-14 ~17 ~115 ~17 minecraft:air
fill ~-14 ~116 ~-14 ~17 ~147 ~17 minecraft:air
fill ~-14 ~148 ~-14 ~17 ~150 ~17 minecraft:air
fill ~-14 ~-56 ~-14 ~17 ~-31 ~17 minecraft:stone replace minecraft:water
place template minecraft:eldravar/necropole/22 ~-14 ~-30 ~-14
execute if block ~3 ~244 ~3 minecraft:blackstone run scoreboard players add #pedacos_necropole eld 1
