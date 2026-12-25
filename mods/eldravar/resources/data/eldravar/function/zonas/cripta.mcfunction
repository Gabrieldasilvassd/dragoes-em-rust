execute positioned 20600 215 20600 run function eldravar:segurar_cripta
execute positioned 20600 215 20600 if loaded ~ ~ ~ run function eldravar:cripta/erguer
execute positioned 20600 215 20600 unless loaded ~ ~ ~ run schedule function eldravar:zonas/cripta 2s
