scoreboard players set #t_arena eld 30
execute if score #onda eld matches 1.. run tellraw @a[distance=..30] {"text":"O desafio já começou!","color":"red"}
execute unless score #onda eld matches 1.. if score #descanso eld matches 1.. run tellraw @a[distance=..30] {"text":"A arena está sendo limpa. Volte em alguns minutos.","color":"gray"}
execute unless score #onda eld matches 1.. unless score #descanso eld matches 1.. at @e[type=minecraft:marker,tag=eld_arena,limit=1] run function eldravar:arena_onda1
