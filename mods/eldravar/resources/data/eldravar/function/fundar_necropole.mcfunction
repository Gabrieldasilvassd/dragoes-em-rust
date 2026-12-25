forceload add ~-110 ~-110 ~2 ~2
forceload add ~-110 ~3 ~2 ~114
forceload add ~3 ~-110 ~114 ~2
forceload add ~3 ~3 ~114 ~114
execute unless loaded ~ ~ ~ run say Carregando o terreno. Repita o comando em 20 segundos.
execute if loaded ~ ~ ~ run function eldravar:necropole/erguer
