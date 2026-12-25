fill ~3 ~-52 ~-65 ~34 ~-21 ~-34 minecraft:air
fill ~3 ~-20 ~-65 ~34 ~11 ~-34 minecraft:air
fill ~3 ~12 ~-65 ~34 ~43 ~-34 minecraft:air
fill ~3 ~44 ~-65 ~34 ~75 ~-34 minecraft:air
place template minecraft:eldravar/cripta/8 ~3 ~-52 ~-65
execute if block ~3 ~6 ~-58 minecraft:cracked_deepslate_bricks run scoreboard players add #pedacos_cripta eld 1
