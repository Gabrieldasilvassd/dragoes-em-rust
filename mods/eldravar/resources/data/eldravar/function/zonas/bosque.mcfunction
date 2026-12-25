execute positioned 20000 215 20600 run function eldravar:segurar_bosque
execute positioned 20000 215 20600 if loaded ~ ~ ~ run function eldravar:bosque/erguer
execute positioned 20000 215 20600 unless loaded ~ ~ ~ run schedule function eldravar:zonas/bosque 2s
