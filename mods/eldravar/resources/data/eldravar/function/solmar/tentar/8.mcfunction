scoreboard players set #ok_solmar eld 0
execute at @e[type=minecraft:marker,tag=eld_centro_solmar,limit=1] positioned ~-106 ~ ~-138 if loaded ~ ~ ~ if loaded ~31 ~ ~ if loaded ~ ~ ~31 if loaded ~31 ~ ~31 positioned ~106 ~ ~138 run scoreboard players set #ok_solmar eld 1
execute if score #ok_solmar eld matches 1 at @e[type=minecraft:marker,tag=eld_centro_solmar,limit=1] run function eldravar:solmar/reino/8
execute if score #ok_solmar eld matches 0 run schedule function eldravar:solmar/tentar/8 1s
