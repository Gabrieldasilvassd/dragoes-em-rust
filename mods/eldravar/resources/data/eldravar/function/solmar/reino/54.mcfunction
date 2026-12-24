fill ~-10 ~-12 ~-10 ~21 ~19 ~21 minecraft:air
fill ~-10 ~20 ~-10 ~21 ~51 ~21 minecraft:air
fill ~-10 ~52 ~-10 ~21 ~83 ~21 minecraft:air
fill ~-10 ~-52 ~-10 ~21 ~-27 ~21 minecraft:stone replace minecraft:water
place template minecraft:eldravar/solmar/54 ~-10 ~-26 ~-10
execute if block ~3 ~23 ~19 minecraft:terracotta run scoreboard players add #pedacos_solmar eld 1
