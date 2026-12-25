fill ~36 ~-37 ~-58 ~67 ~-6 ~-27 minecraft:air
fill ~36 ~-5 ~-58 ~67 ~26 ~-27 minecraft:air
fill ~36 ~27 ~-58 ~67 ~58 ~-27 minecraft:air
place template minecraft:eldravar/duelo/3 ~36 ~-37 ~-58
execute if block ~39 ~3 ~-32 minecraft:grass_block run scoreboard players add #pedacos_duelo eld 1
