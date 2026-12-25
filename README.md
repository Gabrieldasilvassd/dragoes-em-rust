<p align="center"><img src="docs/banner.png" alt="Eldravar, Reinos de Dragões: o dragão Trovaal voando numa tempestade"></p>

<p align="center">
<img src="https://img.shields.io/badge/Minecraft-Java%2026.3-3a5a98" alt="Minecraft Java 26.3">
<img src="https://img.shields.io/badge/feito%20em-Rust-b7410e" alt="Feito em Rust">
<img src="https://img.shields.io/badge/servidor-aberto-4c8c6b" alt="Servidor aberto">
<img src="https://img.shields.io/badge/licença-LGPL--3.0-4c8c6b" alt="Licença LGPL-3.0">
</p>

Um RPG medieval com dragões para o servidor [moddedMC](https://github.com/devmogged/moddedMC-rust). Jure lealdade a um reino, faça comércio em Pedralva, pesque no lago real e ganhe a confiança de um dragão de tempestade.

> **O servidor está aberto.** A capital, os três reinos e os dragões novos já estão no ar. É a primeira versão, então ainda pode haver erros.

## O reino de Pedralva

<p align="center"><img src="docs/reino.jpg" alt="Ilha de Pedralva com castelo na colina, montanha do dragão, vila, plantações e porto"></p>

Uma ilha de 293 × 299 blocos com castelo, vila, montanha do dragão, plantações, porto e florestas.

| Lugar | O que dá para fazer |
| --- | --- |
| Praça | Tocar na fonte dos desejos e pegar as missões do dia |
| Banco | Guardar e sacar coroas |
| Mercado | Vender e comprar itens de outros jogadores |
| Casa dos clãs | Criar um clã e cuidar do cofre dele |
| Arena | Apertar o botão e enfrentar três ondas de inimigos |
| Castelo | Abrir e fechar o portão e soltar fogos |
| Montanha | Chamar o Trovaal no altar do ninho |
| Porto, torre do mago e outros cantos | Achar as 8 relíquias escondidas e ganhar 100 coroas |

<p align="center"><img src="docs/detalhes.jpg" alt="Vistas de perto de lugares do reino"></p>

<details><summary>Ver o mapa de cima</summary><p align="center"><img src="docs/mapa.jpg" alt="Mapa do reino visto de cima"></p></details>

### Moradores

| Quem | O que faz |
| --- | --- |
| Alden, o Negociante | Compra trigo, minério, madeira e couro |
| Brunna, a Espadeira | Vende as lâminas dos três reinos, arcos e escudos |
| Godric, o Armeiro | Vende armaduras nas cores de cada reino |
| Tomé, o Pescador | Vende varas e compra peixes |
| Mirela, a Taverneira | Vende comida e sidra |
| Rurik, o Caçador | Paga por restos de monstros |
| Ysolde, a Domadora | Vende tudo para domar e montar um dragão |

## Launcher

<p align="center"><img src="docs/launcher.png" alt="Launcher de Eldravar: castelo à noite, painéis escuros com as novidades e o botão Jogar"></p>

### [⬇ Baixar o instalador para Windows](https://github.com/Gabrieldasilvassd/dragoes-em-rust/releases/latest/download/Instalar-Eldravar.exe)

É preciso ter o Minecraft Java original. O botão Jogar prepara os mods e entra direto no servidor. O Windows pode avisar que o programa é desconhecido, porque ele não tem assinatura paga.

Um instalador para Windows que deixa tudo pronto: baixa cada mod do site oficial, confere se o arquivo chegou certo, cria o perfil e abre o launcher oficial do Minecraft, que já entra no servidor. Quando sai uma versão nova, ele se atualiza sozinho. A senha da conta nunca passa por ele, e é preciso ter o Minecraft Java original.

Na aba Atualizações a pessoa acompanha o que está sendo feito, o que vem depois e o que já ficou pronto.

<p align="center"><img src="docs/launcher-atualizacoes.jpg" alt="Aba de atualizações do launcher"></p>

Na aba Shaders dá para ligar um shader com um clique (o MakeUp UltraFast é o recomendado, por ser leve), e na aba Mods e pastas a pessoa arrasta os próprios mods, texturas e shaders.

<p align="center"><img src="docs/hud.jpg" alt="Jogo com o shader leve e a HUD de metal: vida, fome, experiência, barra de itens e barra do desafio da arena"></p>

Para montar o seu, coloque `ip:porta` em `launcher/endereco.txt` e rode `launcher/monta.py`.

## Os três reinos

🔵 **Norvendal** · 🟡 **Solmar** · 🔴 **Brasmonte**

Cada reino tem a própria cidade murada, com castelo e trono, 40 casas, 4 parques e 68 moradores. Dá para sentar nos bancos e no trono, dormir, comer na taverna, tomar banho quente, receber a bênção do altar, achar tesouros e conversar com o rei.

<p align="center"><img src="docs/norvendal.jpg" alt="Norvendal, o reino azul, visto de cima"></p>

<details><summary>Ver Solmar</summary><p align="center"><img src="docs/solmar.jpg" alt="Solmar, o reino dourado, visto de cima"></p></details>
<details><summary>Ver Brasmonte</summary><p align="center"><img src="docs/brasmonte.jpg" alt="Brasmonte, o reino vermelho, visto de cima"></p></details>

Quem chega recebe 20 coroas e escolhe um reino. A escolha é definitiva, rende mais 10 coroas, e pessoas do mesmo reino não se ferem.

## Vida no reino

| Comando | Para que serve |
| --- | --- |
| `/menu` | Abre tudo em botões |
| `/spawn`, `/warp`, `/casa` | Viajar pelo mundo |
| `/saldo`, `/pagar`, `/mercado` | Cuidar do dinheiro |
| `/terreno` | Comprar e proteger terras |
| `/cla` | Criar clã, convidar e usar o cofre |
| `/historia` | Seguir a história de Eldravar, capítulo por capítulo |
| `/missao` | Ver e entregar as missões do dia |
| `/kit` | Pegar os kits |
| `/evento` | Ver e entrar nos eventos da semana |

## Lobby e ilhas do céu

<p align="center"><img src="docs/lobby.jpg" alt="Ilha do lobby vista de cima, com a fonte do dragão no centro, a roleta, os portais e a vila"></p>

*Desenho feito fora do jogo.*

| Comando | O que tem lá |
| --- | --- |
| `/lobby` | Encontro sem luta e sem fome, com três minigames e portais |
| `/pve` | Bosque, Cripta e Fornalha: monstros mais fortes que largam material |
| `/evoluir` | 20 níveis pagos com material e coroas, com mais vida e dano |
| `/dungeon` | Cinco ondas e um chefe, a partir do nível 15 |
| `/duelo`, `/pvp` | Lutas em que quem cai não perde itens |
| `/efeitos` | Rastros, auras, asas e efeitos especiais, só visuais |
| `/roleta` | Um giro grátis por dia, com as chances à mostra; só usa coroas do jogo |
| `/jogo` | Chão que Some, Caça às Luzes e Corrida da Torre |

<p align="center"><img src="docs/efeitos.gif" alt="Os 17 efeitos especiais em movimento em volta de um boneco"></p>

*Prévia desenhada fora do jogo com os pontos reais de cada efeito.*

## Moeda, peixes e lâminas

<p align="center"><img src="docs/itens.png" alt="Coroa, Carpa Real, Enguia da Bruma, Lúcio de Prata, Peixe-Dragão e as três lâminas dos reinos"></p>

O **Peixe-Dragão** é o mais raro do lago e vale 60 coroas.

## Dragões

<p align="center"><img src="docs/dragoes.jpg" alt="Dragões de fogo, gelo e raio dentro do Minecraft"></p>

Além do Trovaal, há dragões de fogo, gelo e raio em 12 cores.

| Cuidado | Como funciona |
| --- | --- |
| Ovo | Coloque no chão num lugar que combine com a raça e espere chocar |
| Crescer | O filhote vira jovem e depois adulto, e sobe de nível |
| Alimentar | A fome cai com o tempo |
| Carinho | Escovar melhora o humor |
| Casal | Um macho e uma fêmea bem cuidados deixam um ovo |
| Forja | Sangue e escamas viram espadas e armaduras de fogo, gelo ou raio |

### Casa do dragão

![Casa do dragão, por fora e por dentro](docs/casa-dragao.png)

*Desenho feito a partir da planta da casa, com as texturas do jogo.*

`/casadragao` levanta um estábulo de 11 por 11 no seu terreno por 60 coroas. O **ninho** também pode ser fabricado com feno, couro e fogueira. Perto dele o ovo choca 5 vezes mais rápido, e o dragão se cura mais, sente menos fome e come sozinho a comida que você deixar nos barris. Clique no ninho para ver como todos estão.

## Trovaal, o dragão de tempestade

<p align="center"><img src="docs/poses.png" alt="Trovaal parado, voando e deitado"></p>

| Ação | Como fazer |
| --- | --- |
| Domar | Dar 10 bagas brilhantes |
| Montar | Colocar uma sela e clicar com a mão vazia |
| Subir e descer | Espaço e Alt esquerdo |
| Avançar | W, na direção em que você olha |
| Atacar | R, a cada 3 segundos: fogo queima, gelo freia e raio atordoa |
| Deitar ou seguir | Clicar com um graveto |

*As imagens foram desenhadas fora do jogo, com os modelos, as texturas e as construções reais.*

## Evolução

- [x] Trovaal: domar, selar, montar, voar e soltar raio
- [x] Lojas, moeda, pesca e reinos
- [x] Reino completo com lugares interativos
- [x] Banco, mercado, terrenos, clãs, casas, kits, missões e VIP
- [x] Conferir o visual dentro do Minecraft
- [ ] Trovaal aparecendo sozinho no mundo
- [ ] Punições, cópias automáticas e eventos com hora marcada
- [ ] Chefes
- [x] Cidades e castelos dos três reinos
- [x] Ovos, filhotes, casais, armas e armaduras de dragão
- [x] Dragões de fogo, gelo e raio
- [x] Colocar os reinos e os dragões novos no servidor
- [x] História em capítulos, opcional
- [x] Objetivos e níveis para guildas
- [x] Combate aéreo
- [x] Casa do dragão
- [ ] Disputa entre os reinos

## Compilar

Copie as pastas de `mods` para a pasta `mods` do código do moddedMC e rode `scripts\pack-mod.ps1 -Crate eldravar` e `-Crate trovaal`. A taverna usa itens do mod `farmersdelight`, que já vem no moddedMC. Para erguer o reino, use `/function eldravar:fundar` no centro, de preferência sobre o mar. **O comando substitui uma área de 293 × 299 blocos.**

O reino foi desenhado em `mods/eldravar/arte/reino.py` com o [minecraft-schematic-lab](https://github.com/SimoneRecchia/minecraft-schematic-lab). O `gerar.py` corta o desenho em pedaços que o servidor consegue colocar. Os outros três saem de `reinos.py` e `ilhas.py`, e são erguidos com `/function eldravar:fundar_norvendal`, `fundar_solmar` e `fundar_brasmonte`, a mais de 600 blocos um do outro. O lobby e as ilhas do céu saem de `zonas.py` e `zonas_dados.py`, e sobem todos com `/function eldravar:erguer_zonas`.

## Licença

[LGPL-3.0](LICENSE). As construções, o código de Eldravar e o Trovaal são originais.

**Créditos**

- Os modelos, texturas e animações dos dragões de fogo, gelo e raio, assim como a arte das espadas, armaduras e materiais deles (incluindo o ícone dos ovos), vêm do [Ice and Fire](https://github.com/AlexModGuy/Ice_and_Fire), de **Alexthe666** e **Raptorfarian**, sob a LGPL-3.0. Foram convertidos para funcionar no moddedMC.
- O código também conhece seis dragões do mod **Isle of Berk**, usados com permissão dos autores e sem fins comerciais. A arte deles não está neste repositório, então quem compilar daqui verá essas raças sem visual.
 O projeto não tem ligação com a Mojang nem com a Microsoft.
