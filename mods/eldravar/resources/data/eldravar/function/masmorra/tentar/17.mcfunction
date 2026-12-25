scoreboard players set #ok_masmorra eld 0
execute at @e[type=minecraft:marker,tag=eld_centro_masmorra,limit=1] positioned ~-13 ~ ~18 if loaded ~ ~ ~ if loaded ~31 ~ ~ if loaded ~ ~ ~31 if loaded ~31 ~ ~31 positioned ~13 ~ ~-18 run scoreboard players set #ok_masmorra eld 1
execute if score #ok_masmorra eld matches 1 at @e[type=minecraft:marker,tag=eld_centro_masmorra,limit=1] run function eldravar:masmorra/reino/17
execute if score #ok_masmorra eld matches 0 run schedule function eldravar:masmorra/tentar/17 1s
