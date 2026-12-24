scoreboard players set #ok_solmar eld 0
execute at @e[type=minecraft:marker,tag=eld_centro_solmar,limit=1] positioned ~-10 ~ ~54 if loaded ~ ~ ~ if loaded ~31 ~ ~ if loaded ~ ~ ~31 if loaded ~31 ~ ~31 positioned ~10 ~ ~-54 run scoreboard players set #ok_solmar eld 1
execute if score #ok_solmar eld matches 1 at @e[type=minecraft:marker,tag=eld_centro_solmar,limit=1] run function eldravar:solmar/reino/76
execute if score #ok_solmar eld matches 0 run schedule function eldravar:solmar/tentar/76 1s
