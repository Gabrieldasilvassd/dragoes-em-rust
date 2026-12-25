fill ~4 ~-37 ~-58 ~35 ~-6 ~-27 minecraft:air
fill ~4 ~-5 ~-58 ~35 ~26 ~-27 minecraft:air
fill ~4 ~27 ~-58 ~35 ~58 ~-27 minecraft:air
place template minecraft:eldravar/duelo/2 ~4 ~-37 ~-58
execute if block ~24 ~39 ~-27 minecraft:blue_concrete_stairs run scoreboard players add #pedacos_duelo eld 1
