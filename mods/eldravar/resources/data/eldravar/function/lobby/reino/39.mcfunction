fill ~80 ~-49 ~48 ~111 ~-18 ~79 minecraft:air
fill ~80 ~-17 ~48 ~111 ~14 ~79 minecraft:air
fill ~80 ~15 ~48 ~111 ~46 ~79 minecraft:air
fill ~80 ~47 ~48 ~111 ~78 ~79 minecraft:air
place template minecraft:eldravar/lobby/39 ~80 ~-49 ~48
execute if block ~80 ~3 ~70 minecraft:grass_block run scoreboard players add #pedacos_lobby eld 1
