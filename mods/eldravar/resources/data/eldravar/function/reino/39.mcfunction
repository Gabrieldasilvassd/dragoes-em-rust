fill ~-18 ~-12 ~32 ~13 ~19 ~63 minecraft:air
fill ~-18 ~20 ~32 ~13 ~51 ~63 minecraft:air
fill ~-18 ~52 ~32 ~13 ~83 ~63 minecraft:air
fill ~-18 ~-52 ~32 ~13 ~-27 ~63 minecraft:stone replace minecraft:water
place template minecraft:eldravar/39 ~-18 ~-26 ~32
execute if block ~8 ~34 ~32 minecraft:blue_concrete run scoreboard players add #pedacos eld 1
