fill ~14 ~-12 ~96 ~45 ~19 ~127 minecraft:air
fill ~14 ~20 ~96 ~45 ~51 ~127 minecraft:air
fill ~14 ~52 ~96 ~45 ~83 ~127 minecraft:air
fill ~14 ~-52 ~96 ~45 ~-27 ~127 minecraft:stone replace minecraft:water
place template minecraft:eldravar/60 ~14 ~-26 ~96
execute if block ~15 ~7 ~127 minecraft:bricks run scoreboard players add #pedacos eld 1
