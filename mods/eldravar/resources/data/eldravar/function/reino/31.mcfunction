fill ~46 ~-12 ~0 ~77 ~19 ~31 minecraft:air
fill ~46 ~20 ~0 ~77 ~51 ~31 minecraft:air
fill ~46 ~52 ~0 ~77 ~83 ~31 minecraft:air
fill ~46 ~-52 ~0 ~77 ~-27 ~31 minecraft:stone replace minecraft:water
place template minecraft:eldravar/31 ~46 ~-26 ~0
execute if block ~46 ~-3 ~15 minecraft:stone run scoreboard players add #pedacos eld 1
