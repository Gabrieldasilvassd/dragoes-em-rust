fill ~35 ~-47 ~-33 ~66 ~-16 ~-2 minecraft:air
fill ~35 ~-15 ~-33 ~66 ~16 ~-2 minecraft:air
fill ~35 ~17 ~-33 ~66 ~48 ~-2 minecraft:air
place template minecraft:eldravar/pvp/15 ~35 ~-47 ~-33
execute if block ~53 ~7 ~-3 minecraft:mossy_stone_bricks run scoreboard players add #pedacos_pvp eld 1
