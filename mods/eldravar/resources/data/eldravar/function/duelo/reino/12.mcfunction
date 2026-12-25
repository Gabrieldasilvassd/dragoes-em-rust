fill ~-60 ~-37 ~38 ~-29 ~-6 ~69 minecraft:air
fill ~-60 ~-5 ~38 ~-29 ~26 ~69 minecraft:air
fill ~-60 ~27 ~38 ~-29 ~58 ~69 minecraft:air
place template minecraft:eldravar/duelo/12 ~-60 ~-37 ~38
execute if block ~-29 ~2 ~45 minecraft:grass_block run scoreboard players add #pedacos_duelo eld 1
