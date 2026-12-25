scoreboard players set #ok_masmorra eld 0
execute at @e[type=minecraft:marker,tag=eld_centro_masmorra,limit=1] positioned ~19 ~ ~-78 if loaded ~ ~ ~ if loaded ~31 ~ ~ if loaded ~ ~ ~31 if loaded ~31 ~ ~31 positioned ~-19 ~ ~78 run scoreboard players set #ok_masmorra eld 1
execute if score #ok_masmorra eld matches 1 at @e[type=minecraft:marker,tag=eld_centro_masmorra,limit=1] run function eldravar:masmorra/reino/3
execute if score #ok_masmorra eld matches 0 run schedule function eldravar:masmorra/tentar/3 1s
