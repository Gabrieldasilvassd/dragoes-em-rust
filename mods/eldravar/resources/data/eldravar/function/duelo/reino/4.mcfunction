fill ~-60 ~-37 ~-26 ~-29 ~-6 ~5 minecraft:air
fill ~-60 ~-5 ~-26 ~-29 ~26 ~5 minecraft:air
fill ~-60 ~27 ~-26 ~-29 ~58 ~5 minecraft:air
place template minecraft:eldravar/duelo/4 ~-60 ~-37 ~-26
execute if block ~-29 ~33 ~-23 minecraft:blue_concrete_stairs run scoreboard players add #pedacos_duelo eld 1
