forceload add ~-150 ~-100 ~12 ~62
forceload add ~-150 ~63 ~12 ~225
forceload add ~13 ~-100 ~175 ~62
forceload add ~13 ~63 ~175 ~225
execute unless loaded ~ ~ ~ run say Carregando o terreno. Repita o comando em 20 segundos.
execute if loaded ~ ~ ~ run function eldravar:erguer
