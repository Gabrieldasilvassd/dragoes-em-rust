fill ~-29 ~-52 ~-97 ~2 ~-21 ~-66 minecraft:air
fill ~-29 ~-20 ~-97 ~2 ~11 ~-66 minecraft:air
fill ~-29 ~12 ~-97 ~2 ~43 ~-66 minecraft:air
fill ~-29 ~44 ~-97 ~2 ~75 ~-66 minecraft:air
place template minecraft:eldravar/cripta/2 ~-29 ~-52 ~-97
execute if block ~1 ~8 ~-66 minecraft:deepslate_bricks run scoreboard players add #pedacos_cripta eld 1
