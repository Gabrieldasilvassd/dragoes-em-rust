fill ~54 ~-12 ~86 ~85 ~19 ~117 minecraft:air
fill ~54 ~20 ~86 ~85 ~51 ~117 minecraft:air
fill ~54 ~52 ~86 ~85 ~83 ~117 minecraft:air
fill ~54 ~-52 ~86 ~85 ~-27 ~117 minecraft:stone replace minecraft:water
place template minecraft:eldravar/norvendal/89 ~54 ~-26 ~86
execute if block ~85 ~30 ~86 minecraft:blue_concrete_stairs run scoreboard players add #pedacos_norvendal eld 1
