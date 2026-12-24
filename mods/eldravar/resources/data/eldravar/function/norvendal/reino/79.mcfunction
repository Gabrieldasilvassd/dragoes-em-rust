fill ~86 ~-12 ~54 ~117 ~19 ~85 minecraft:air
fill ~86 ~20 ~54 ~117 ~51 ~85 minecraft:air
fill ~86 ~52 ~54 ~117 ~83 ~85 minecraft:air
fill ~86 ~-52 ~54 ~117 ~-27 ~85 minecraft:stone replace minecraft:water
place template minecraft:eldravar/norvendal/79 ~86 ~-26 ~54
execute if block ~86 ~30 ~85 minecraft:blue_concrete_stairs run scoreboard players add #pedacos_norvendal eld 1
