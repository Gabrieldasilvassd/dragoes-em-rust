scoreboard players set #ok_cripta eld 0
execute at @e[type=minecraft:marker,tag=eld_centro_cripta,limit=1] positioned ~35 ~ ~-33 if loaded ~ ~ ~ if loaded ~31 ~ ~ if loaded ~ ~ ~31 if loaded ~31 ~ ~31 positioned ~-35 ~ ~33 run scoreboard players set #ok_cripta eld 1
execute if score #ok_cripta eld matches 1 at @e[type=minecraft:marker,tag=eld_centro_cripta,limit=1] run function eldravar:cripta/reino/15
execute if score #ok_cripta eld matches 0 run schedule function eldravar:cripta/tentar/15 1s
