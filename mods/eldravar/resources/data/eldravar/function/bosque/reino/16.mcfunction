fill ~32 ~-48 ~-33 ~63 ~-17 ~-2 minecraft:air
fill ~32 ~-16 ~-33 ~63 ~15 ~-2 minecraft:air
fill ~32 ~16 ~-33 ~63 ~47 ~-2 minecraft:air
fill ~32 ~48 ~-33 ~63 ~79 ~-2 minecraft:air
place template minecraft:eldravar/bosque/16 ~32 ~-48 ~-33
execute if block ~54 ~6 ~-10 minecraft:mossy_cobblestone run scoreboard players add #pedacos_bosque eld 1
