fill ~-93 ~-52 ~-97 ~-62 ~-21 ~-66 minecraft:air
fill ~-93 ~-20 ~-97 ~-62 ~11 ~-66 minecraft:air
fill ~-93 ~12 ~-97 ~-62 ~43 ~-66 minecraft:air
fill ~-93 ~44 ~-97 ~-62 ~75 ~-66 minecraft:air
place template minecraft:eldravar/cripta/0 ~-93 ~-52 ~-97
execute if block ~-62 ~1 ~-66 minecraft:grass_block run scoreboard players add #pedacos_cripta eld 1
