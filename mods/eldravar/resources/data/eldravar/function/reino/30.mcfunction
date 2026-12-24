fill ~14 ~-12 ~0 ~45 ~19 ~31 minecraft:air
fill ~14 ~20 ~0 ~45 ~51 ~31 minecraft:air
fill ~14 ~52 ~0 ~45 ~83 ~31 minecraft:air
fill ~14 ~-52 ~0 ~45 ~-27 ~31 minecraft:stone replace minecraft:water
place template minecraft:eldravar/30 ~14 ~-26 ~0
execute if block ~30 ~38 ~30 minecraft:blue_concrete run scoreboard players add #pedacos eld 1
