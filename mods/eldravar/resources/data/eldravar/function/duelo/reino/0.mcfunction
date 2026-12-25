fill ~-60 ~-37 ~-58 ~-29 ~-6 ~-27 minecraft:air
fill ~-60 ~-5 ~-58 ~-29 ~26 ~-27 minecraft:air
fill ~-60 ~27 ~-58 ~-29 ~58 ~-27 minecraft:air
place template minecraft:eldravar/duelo/0 ~-60 ~-37 ~-58
execute if block ~-29 ~33 ~-27 minecraft:blue_concrete_stairs run scoreboard players add #pedacos_duelo eld 1
