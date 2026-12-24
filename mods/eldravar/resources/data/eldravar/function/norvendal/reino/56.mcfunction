fill ~54 ~-12 ~-10 ~85 ~19 ~21 minecraft:air
fill ~54 ~20 ~-10 ~85 ~51 ~21 minecraft:air
fill ~54 ~52 ~-10 ~85 ~83 ~21 minecraft:air
fill ~54 ~-52 ~-10 ~85 ~-27 ~21 minecraft:stone replace minecraft:water
place template minecraft:eldravar/norvendal/56 ~54 ~-26 ~-10
execute if block ~77 ~18 ~-6 minecraft:blue_concrete run scoreboard players add #pedacos_norvendal eld 1
