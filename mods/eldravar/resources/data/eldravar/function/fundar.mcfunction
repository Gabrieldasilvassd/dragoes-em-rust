kill @e[type=minecraft:marker,tag=eld_centro]
forceload add ~-40 ~-40 ~40 ~40
summon minecraft:marker ~ ~ ~ {Tags:["eld_centro"]}
schedule function eldravar:erguer 5s
say Fundando Pedralva em 5 segundos
