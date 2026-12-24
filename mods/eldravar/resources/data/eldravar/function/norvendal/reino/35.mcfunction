fill ~86 ~-12 ~-74 ~117 ~19 ~-43 minecraft:air
fill ~86 ~20 ~-74 ~117 ~51 ~-43 minecraft:air
fill ~86 ~52 ~-74 ~117 ~83 ~-43 minecraft:air
fill ~86 ~-52 ~-74 ~117 ~-27 ~-43 minecraft:stone replace minecraft:water
place template minecraft:eldravar/norvendal/35 ~86 ~-26 ~-74
execute if block ~115 ~47 ~-73 minecraft:stone run scoreboard players add #pedacos_norvendal eld 1
