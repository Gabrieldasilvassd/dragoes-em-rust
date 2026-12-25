fill ~50 ~-12 ~18 ~81 ~19 ~49 minecraft:air
fill ~50 ~20 ~18 ~81 ~51 ~49 minecraft:air
fill ~50 ~52 ~18 ~81 ~83 ~49 minecraft:air
fill ~50 ~84 ~18 ~81 ~115 ~49 minecraft:air
fill ~50 ~116 ~18 ~81 ~147 ~49 minecraft:air
fill ~50 ~148 ~18 ~81 ~150 ~49 minecraft:air
fill ~50 ~-56 ~18 ~81 ~-31 ~49 minecraft:stone replace minecraft:water
place template minecraft:eldravar/forja/31 ~50 ~-30 ~18
execute if block ~50 ~215 ~18 minecraft:cracked_polished_blackstone_bricks run scoreboard players add #pedacos_forja eld 1
