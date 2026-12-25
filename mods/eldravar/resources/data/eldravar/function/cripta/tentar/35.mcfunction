scoreboard players set #ok_cripta eld 0
execute at @e[type=minecraft:marker,tag=eld_centro_cripta,limit=1] positioned ~-29 ~ ~95 if loaded ~ ~ ~ if loaded ~31 ~ ~ if loaded ~ ~ ~31 if loaded ~31 ~ ~31 positioned ~29 ~ ~-95 run scoreboard players set #ok_cripta eld 1
execute if score #ok_cripta eld matches 1 at @e[type=minecraft:marker,tag=eld_centro_cripta,limit=1] run function eldravar:cripta/reino/35
execute if score #ok_cripta eld matches 0 run schedule function eldravar:cripta/tentar/35 1s
