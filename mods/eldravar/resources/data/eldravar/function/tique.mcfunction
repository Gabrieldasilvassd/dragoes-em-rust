function eldravar:interagir
execute as @a[tag=!eld_visto] run function eldravar:chegada
scoreboard players enable @a[tag=!eld_jurado] reino
execute as @a[tag=!eld_jurado] if score @s reino matches 1 run function eldravar:jurar_norvendal
execute as @a[tag=!eld_jurado] if score @s reino matches 2 run function eldravar:jurar_solmar
execute as @a[tag=!eld_jurado] if score @s reino matches 3 run function eldravar:jurar_brasmonte
