fill ~80 ~-49 ~-80 ~111 ~-18 ~-49 minecraft:air
fill ~80 ~-17 ~-80 ~111 ~14 ~-49 minecraft:air
fill ~80 ~15 ~-80 ~111 ~46 ~-49 minecraft:air
fill ~80 ~47 ~-80 ~111 ~78 ~-49 minecraft:air
place template minecraft:eldravar/lobby/11 ~80 ~-49 ~-80
execute if block ~90 ~1 ~-49 minecraft:grass_block run scoreboard players add #pedacos_lobby eld 1
