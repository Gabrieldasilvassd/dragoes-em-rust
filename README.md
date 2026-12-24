# Dragões em Rust

Dragões originais para Minecraft Java 26.3, feitos em Rust para o servidor [moddedMC](https://github.com/devmogged/moddedMC-rust).

> **Em desenvolvimento.** Ainda não foi jogado por ninguém. Uma etapa só vira **Pronto** depois de testada no servidor.

## Trovaal, o dragão de tempestade

![Prévia do modelo do Trovaal em quatro poses](docs/trovaal.png)

*Prévia desenhada fora do jogo, com o modelo e a textura reais.*

Azul e prata, chifres longos e quatro asas.

| Etapa | Situação |
| --- | --- |
| Modelo, textura e 7 animações | Feito, falta ver no jogo |
| Ganhar confiança com bagas brilhantes | Código feito, falta testar |
| Sela, montar, sentar e seguir | Código feito, falta testar |
| Voar | Código feito, falta testar |
| Soltar raio | Código feito, falta testar |
| Aparecer sozinho no mundo | A fazer |
| Ovos, filhotes e ninhos | A fazer |

### Como vai funcionar

- **Domar:** dê 10 bagas brilhantes.
- **Montar:** coloque uma sela e clique com a mão vazia.
- **Voar:** espaço sobe, Alt esquerdo desce, W vai para onde você olha.
- **Raio:** R, a cada 3 segundos.
- **Graveto:** senta ou volta a seguir.

## Compilar

Copie `mods/trovaal` para a pasta `mods` do código do moddedMC e rode `scripts\pack-mod.ps1 -Crate trovaal`. O modelo é gerado por `mods/trovaal/arte/gerar.py`.

## Licença

[LGPL-3.0](LICENSE). Modelo, textura e código do Trovaal são originais deste projeto, que não tem ligação com a Mojang ou a Microsoft.
