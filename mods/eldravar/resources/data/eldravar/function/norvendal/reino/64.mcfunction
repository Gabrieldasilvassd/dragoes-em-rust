fill ~-42 ~-12 ~22 ~-11 ~19 ~53 minecraft:air
fill ~-42 ~20 ~22 ~-11 ~51 ~53 minecraft:air
fill ~-42 ~52 ~22 ~-11 ~83 ~53 minecraft:air
fill ~-42 ~-52 ~22 ~-11 ~-27 ~53 minecraft:stone replace minecraft:water
place template minecraft:eldravar/norvendal/64 ~-42 ~-26 ~22
execute if block ~-20 ~19 ~33 minecraft:blue_concrete run scoreboard players add #pedacos_norvendal eld 1
