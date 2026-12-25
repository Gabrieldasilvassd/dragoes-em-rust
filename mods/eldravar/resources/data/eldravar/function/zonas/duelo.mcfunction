execute positioned 20600 215 20000 run function eldravar:segurar_duelo
execute positioned 20600 215 20000 if loaded ~ ~ ~ run function eldravar:duelo/erguer
execute positioned 20600 215 20000 unless loaded ~ ~ ~ run schedule function eldravar:zonas/duelo 2s
