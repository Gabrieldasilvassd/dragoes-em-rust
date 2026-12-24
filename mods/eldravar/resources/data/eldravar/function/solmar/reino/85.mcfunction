fill ~-74 ~-12 ~86 ~-43 ~19 ~117 minecraft:air
fill ~-74 ~20 ~86 ~-43 ~51 ~117 minecraft:air
fill ~-74 ~52 ~86 ~-43 ~83 ~117 minecraft:air
fill ~-74 ~-52 ~86 ~-43 ~-27 ~117 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/85 ~-74 ~-26 ~86
execute if block ~-54 ~15 ~96 minecraft:brick_slab run scoreboard players add #pedacos_solmar eld 1
