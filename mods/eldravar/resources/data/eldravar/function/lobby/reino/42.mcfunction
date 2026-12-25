fill ~-16 ~-49 ~80 ~15 ~-18 ~111 minecraft:air
fill ~-16 ~-17 ~80 ~15 ~14 ~111 minecraft:air
fill ~-16 ~15 ~80 ~15 ~46 ~111 minecraft:air
fill ~-16 ~47 ~80 ~15 ~78 ~111 minecraft:air
place template minecraft:eldravar/lobby/42 ~-16 ~-49 ~80
execute if block ~-10 ~2 ~105 minecraft:grass_block run scoreboard players add #pedacos_lobby eld 1
