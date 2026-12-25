fill ~-29 ~-52 ~-65 ~2 ~-21 ~-34 minecraft:air
fill ~-29 ~-20 ~-65 ~2 ~11 ~-34 minecraft:air
fill ~-29 ~12 ~-65 ~2 ~43 ~-34 minecraft:air
fill ~-29 ~44 ~-65 ~2 ~75 ~-34 minecraft:air
place template minecraft:eldravar/cripta/7 ~-29 ~-52 ~-65
execute if block ~1 ~8 ~-58 minecraft:deepslate_bricks run scoreboard players add #pedacos_cripta eld 1
