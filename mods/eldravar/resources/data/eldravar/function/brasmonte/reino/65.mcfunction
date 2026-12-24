fill ~-10 ~-12 ~22 ~21 ~19 ~53 minecraft:air
fill ~-10 ~20 ~22 ~21 ~51 ~53 minecraft:air
fill ~-10 ~52 ~22 ~21 ~83 ~53 minecraft:air
fill ~-10 ~-52 ~22 ~21 ~-27 ~53 minecraft:stone replace minecraft:water
place template minecraft:eldravar/brasmonte/65 ~-10 ~-26 ~22
execute if block ~21 ~24 ~33 minecraft:red_nether_bricks run scoreboard players add #pedacos_brasmonte eld 1
