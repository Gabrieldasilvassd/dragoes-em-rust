fill ~-18 ~-12 ~96 ~13 ~19 ~127 minecraft:air
fill ~-18 ~20 ~96 ~13 ~51 ~127 minecraft:air
fill ~-18 ~52 ~96 ~13 ~83 ~127 minecraft:air
fill ~-18 ~-52 ~96 ~13 ~-27 ~127 minecraft:stone replace minecraft:water
place template minecraft:eldravar/59 ~-18 ~-26 ~96
execute if block ~-14 ~7 ~122 minecraft:bricks run scoreboard players add #pedacos eld 1
