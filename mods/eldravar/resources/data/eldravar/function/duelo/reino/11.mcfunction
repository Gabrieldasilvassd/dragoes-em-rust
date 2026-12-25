fill ~36 ~-37 ~6 ~67 ~-6 ~37 minecraft:air
fill ~36 ~-5 ~6 ~67 ~26 ~37 minecraft:air
fill ~36 ~27 ~6 ~67 ~58 ~37 minecraft:air
place template minecraft:eldravar/duelo/11 ~36 ~-37 ~6
execute if block ~36 ~3 ~37 minecraft:grass_block run scoreboard players add #pedacos_duelo eld 1
