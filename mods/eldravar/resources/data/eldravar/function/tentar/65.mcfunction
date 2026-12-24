scoreboard players set #ok eld 0
execute at @e[type=minecraft:marker,tag=eld_centro,limit=1] positioned ~-114 ~ ~128 if loaded ~ ~ ~ if loaded ~31 ~ ~ if loaded ~ ~ ~31 if loaded ~31 ~ ~31 positioned ~114 ~ ~-128 run scoreboard players set #ok eld 1
execute if score #ok eld matches 1 at @e[type=minecraft:marker,tag=eld_centro,limit=1] run function eldravar:reino/65
execute if score #ok eld matches 0 run schedule function eldravar:tentar/65 1s
