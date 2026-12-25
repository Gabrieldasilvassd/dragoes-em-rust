fill ~-29 ~-52 ~-33 ~2 ~-21 ~-2 minecraft:air
fill ~-29 ~-20 ~-33 ~2 ~11 ~-2 minecraft:air
fill ~-29 ~12 ~-33 ~2 ~43 ~-2 minecraft:air
fill ~-29 ~44 ~-33 ~2 ~75 ~-2 minecraft:air
place template minecraft:eldravar/cripta/13 ~-29 ~-52 ~-33
execute if block ~0 ~32 ~-28 minecraft:deepslate_bricks run scoreboard players add #pedacos_cripta eld 1
