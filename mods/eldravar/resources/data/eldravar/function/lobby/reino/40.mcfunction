fill ~-80 ~-49 ~80 ~-49 ~-18 ~111 minecraft:air
fill ~-80 ~-17 ~80 ~-49 ~14 ~111 minecraft:air
fill ~-80 ~15 ~80 ~-49 ~46 ~111 minecraft:air
fill ~-80 ~47 ~80 ~-49 ~78 ~111 minecraft:air
place template minecraft:eldravar/lobby/40 ~-80 ~-49 ~80
execute if block ~-63 ~3 ~85 minecraft:grass_block run scoreboard players add #pedacos_lobby eld 1
