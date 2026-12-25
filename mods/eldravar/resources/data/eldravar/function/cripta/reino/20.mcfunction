fill ~3 ~-52 ~-1 ~34 ~-21 ~30 minecraft:air
fill ~3 ~-20 ~-1 ~34 ~11 ~30 minecraft:air
fill ~3 ~12 ~-1 ~34 ~43 ~30 minecraft:air
fill ~3 ~44 ~-1 ~34 ~75 ~30 minecraft:air
place template minecraft:eldravar/cripta/20 ~3 ~-52 ~-1
execute if block ~12 ~29 ~19 minecraft:deepslate_bricks run scoreboard players add #pedacos_cripta eld 1
