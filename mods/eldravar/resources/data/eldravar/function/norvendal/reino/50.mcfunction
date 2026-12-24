fill ~-138 ~-12 ~-10 ~-107 ~19 ~21 minecraft:air
fill ~-138 ~20 ~-10 ~-107 ~51 ~21 minecraft:air
fill ~-138 ~52 ~-10 ~-107 ~83 ~21 minecraft:air
fill ~-138 ~-52 ~-10 ~-107 ~-27 ~21 minecraft:stone replace minecraft:water
place template minecraft:eldravar/norvendal/50 ~-138 ~-26 ~-10
execute if block ~-119 ~34 ~9 minecraft:blue_concrete run scoreboard players add #pedacos_norvendal eld 1
