execute positioned 20000 215 20000 run function eldravar:segurar_lobby
execute positioned 20000 215 20000 if loaded ~ ~ ~ run function eldravar:lobby/erguer
execute positioned 20000 215 20000 unless loaded ~ ~ ~ run schedule function eldravar:zonas/lobby 2s
