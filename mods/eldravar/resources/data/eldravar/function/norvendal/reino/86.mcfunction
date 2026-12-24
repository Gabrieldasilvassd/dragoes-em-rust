fill ~-42 ~-12 ~86 ~-11 ~19 ~117 minecraft:air
fill ~-42 ~20 ~86 ~-11 ~51 ~117 minecraft:air
fill ~-42 ~52 ~86 ~-11 ~83 ~117 minecraft:air
fill ~-42 ~-52 ~86 ~-11 ~-27 ~117 minecraft:stone replace minecraft:water
place template minecraft:eldravar/norvendal/86 ~-42 ~-26 ~86
execute if block ~-30 ~33 ~116 minecraft:blue_concrete_slab run scoreboard players add #pedacos_norvendal eld 1
