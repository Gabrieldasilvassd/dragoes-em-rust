fill ~36 ~-37 ~38 ~67 ~-6 ~69 minecraft:air
fill ~36 ~-5 ~38 ~67 ~26 ~69 minecraft:air
fill ~36 ~27 ~38 ~67 ~58 ~69 minecraft:air
place template minecraft:eldravar/duelo/15 ~36 ~-37 ~38
execute if block ~36 ~2 ~39 minecraft:grass_block run scoreboard players add #pedacos_duelo eld 1
