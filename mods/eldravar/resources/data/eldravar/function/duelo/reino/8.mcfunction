fill ~-60 ~-37 ~6 ~-29 ~-6 ~37 minecraft:air
fill ~-60 ~-5 ~6 ~-29 ~26 ~37 minecraft:air
fill ~-60 ~27 ~6 ~-29 ~58 ~37 minecraft:air
place template minecraft:eldravar/duelo/8 ~-60 ~-37 ~6
execute if block ~-29 ~33 ~27 minecraft:blue_concrete_stairs run scoreboard players add #pedacos_duelo eld 1
