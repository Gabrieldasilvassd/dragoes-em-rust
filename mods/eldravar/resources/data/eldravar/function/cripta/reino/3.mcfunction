fill ~3 ~-52 ~-97 ~34 ~-21 ~-66 minecraft:air
fill ~3 ~-20 ~-97 ~34 ~11 ~-66 minecraft:air
fill ~3 ~12 ~-97 ~34 ~43 ~-66 minecraft:air
fill ~3 ~44 ~-97 ~34 ~75 ~-66 minecraft:air
place template minecraft:eldravar/cripta/3 ~3 ~-52 ~-97
execute if block ~3 ~6 ~-66 minecraft:deepslate_bricks run scoreboard players add #pedacos_cripta eld 1
