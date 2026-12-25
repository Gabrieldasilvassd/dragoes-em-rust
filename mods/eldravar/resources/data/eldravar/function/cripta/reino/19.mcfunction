fill ~-29 ~-52 ~-1 ~2 ~-21 ~30 minecraft:air
fill ~-29 ~-20 ~-1 ~2 ~11 ~30 minecraft:air
fill ~-29 ~12 ~-1 ~2 ~43 ~30 minecraft:air
fill ~-29 ~44 ~-1 ~2 ~75 ~30 minecraft:air
place template minecraft:eldravar/cripta/19 ~-29 ~-52 ~-1
execute if block ~0 ~32 ~12 minecraft:deepslate_bricks run scoreboard players add #pedacos_cripta eld 1
