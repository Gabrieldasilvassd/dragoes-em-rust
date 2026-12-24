fill ~-10 ~-12 ~86 ~21 ~19 ~117 minecraft:air
fill ~-10 ~20 ~86 ~21 ~51 ~117 minecraft:air
fill ~-10 ~52 ~86 ~21 ~83 ~117 minecraft:air
fill ~-10 ~-52 ~86 ~21 ~-27 ~117 minecraft:stone replace minecraft:water
place template minecraft:eldravar/norvendal/87 ~-10 ~-26 ~86
execute if block ~12 ~31 ~117 minecraft:blue_concrete_slab run scoreboard players add #pedacos_norvendal eld 1
