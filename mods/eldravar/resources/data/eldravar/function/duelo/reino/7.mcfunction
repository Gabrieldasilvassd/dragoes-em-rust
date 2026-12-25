fill ~36 ~-37 ~-26 ~67 ~-6 ~5 minecraft:air
fill ~36 ~-5 ~-26 ~67 ~26 ~5 minecraft:air
fill ~36 ~27 ~-26 ~67 ~58 ~5 minecraft:air
place template minecraft:eldravar/duelo/7 ~36 ~-37 ~-26
execute if block ~51 ~3 ~-12 minecraft:grass_block run scoreboard players add #pedacos_duelo eld 1
