fill ~-138 ~-12 ~-106 ~-107 ~19 ~-75 minecraft:air
fill ~-138 ~20 ~-106 ~-107 ~51 ~-75 minecraft:air
fill ~-138 ~52 ~-106 ~-107 ~83 ~-75 minecraft:air
fill ~-138 ~-52 ~-106 ~-107 ~-27 ~-75 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/17 ~-138 ~-26 ~-106
execute if block ~-107 ~0 ~-75 minecraft:grass_block run scoreboard players add #pedacos_solmar eld 1
