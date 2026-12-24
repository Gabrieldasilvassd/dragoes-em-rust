fill ~14 ~-12 ~-32 ~45 ~19 ~-1 minecraft:air
fill ~14 ~20 ~-32 ~45 ~51 ~-1 minecraft:air
fill ~14 ~52 ~-32 ~45 ~83 ~-1 minecraft:air
fill ~14 ~-52 ~-32 ~45 ~-27 ~-1 minecraft:stone replace minecraft:water
place template minecraft:eldravar/21 ~14 ~-26 ~-32
execute if block ~14 ~68 ~-18 minecraft:blue_concrete run scoreboard players add #pedacos eld 1
