fill ~32 ~-48 ~-1 ~63 ~-17 ~30 minecraft:air
fill ~32 ~-16 ~-1 ~63 ~15 ~30 minecraft:air
fill ~32 ~16 ~-1 ~63 ~47 ~30 minecraft:air
fill ~32 ~48 ~-1 ~63 ~79 ~30 minecraft:air
place template minecraft:eldravar/bosque/23 ~32 ~-48 ~-1
execute if block ~56 ~6 ~4 minecraft:mossy_cobblestone run scoreboard players add #pedacos_bosque eld 1
