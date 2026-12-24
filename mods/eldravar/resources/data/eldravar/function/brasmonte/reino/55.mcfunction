fill ~22 ~-12 ~-10 ~53 ~19 ~21 minecraft:air
fill ~22 ~20 ~-10 ~53 ~51 ~21 minecraft:air
fill ~22 ~52 ~-10 ~53 ~83 ~21 minecraft:air
fill ~22 ~-52 ~-10 ~53 ~-27 ~21 minecraft:stone replace minecraft:water
place template minecraft:eldravar/brasmonte/55 ~22 ~-26 ~-10
execute if block ~39 ~19 ~-6 minecraft:red_nether_bricks run scoreboard players add #pedacos_brasmonte eld 1
