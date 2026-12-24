fill ~86 ~-12 ~-106 ~117 ~19 ~-75 minecraft:air
fill ~86 ~20 ~-106 ~117 ~51 ~-75 minecraft:air
fill ~86 ~52 ~-106 ~117 ~83 ~-75 minecraft:air
fill ~86 ~-52 ~-106 ~117 ~-27 ~-75 minecraft:stone replace minecraft:water
place template minecraft:eldravar/norvendal/24 ~86 ~-26 ~-106
execute if block ~112 ~48 ~-83 minecraft:stone run scoreboard players add #pedacos_norvendal eld 1
