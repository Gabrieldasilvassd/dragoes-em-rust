scoreboard players set #ok_lobby eld 0
execute at @e[type=minecraft:marker,tag=eld_centro_lobby,limit=1] positioned ~-112 ~ ~16 if loaded ~ ~ ~ if loaded ~31 ~ ~ if loaded ~ ~ ~31 if loaded ~31 ~ ~31 positioned ~112 ~ ~-16 run scoreboard players set #ok_lobby eld 1
execute if score #ok_lobby eld matches 1 at @e[type=minecraft:marker,tag=eld_centro_lobby,limit=1] run function eldravar:lobby/reino/26
execute if score #ok_lobby eld matches 0 run schedule function eldravar:lobby/tentar/26 1s
