fill ~150 ~-12 ~-10 ~181 ~19 ~21 minecraft:air
fill ~150 ~20 ~-10 ~181 ~51 ~21 minecraft:air
fill ~150 ~52 ~-10 ~181 ~83 ~21 minecraft:air
place template minecraft:eldravar/solmar/59 ~150 ~-26 ~-10
execute if block ~150 ~-8 ~-1 minecraft:grass_block run scoreboard players add #pedacos_solmar eld 1
