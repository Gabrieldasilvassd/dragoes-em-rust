fill ~-28 ~-37 ~-58 ~3 ~-6 ~-27 minecraft:air
fill ~-28 ~-5 ~-58 ~3 ~26 ~-27 minecraft:air
fill ~-28 ~27 ~-58 ~3 ~58 ~-27 minecraft:air
place template minecraft:eldravar/duelo/1 ~-28 ~-37 ~-58
execute if block ~-24 ~39 ~-27 minecraft:blue_concrete_stairs run scoreboard players add #pedacos_duelo eld 1
