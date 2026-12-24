<p align="center"><img src="docs/banner.png" alt="Eldravar, Reinos de Dragões: o dragão Trovaal voando numa tempestade"></p>

<p align="center">
<img src="https://img.shields.io/badge/Minecraft-Java%2026.3-3a5a98" alt="Minecraft Java 26.3">
<img src="https://img.shields.io/badge/feito%20em-Rust-b7410e" alt="Feito em Rust">
<img src="https://img.shields.io/badge/situação-em%20desenvolvimento-d9a441" alt="Em desenvolvimento">
<img src="https://img.shields.io/badge/licença-LGPL--3.0-4c8c6b" alt="Licença LGPL-3.0">
</p>

Um RPG medieval com dragões para o servidor [moddedMC](https://github.com/devmogged/moddedMC-rust). Jure lealdade a um reino, faça comércio em Pedralva, pesque no lago real e ganhe a confiança de um dragão de tempestade.

> **Ainda não está aberto para jogar.** O que está marcado como testado passou com um jogador automático. Falta ver tudo dentro do Minecraft.

## Pedralva, a capital

<p align="center"><img src="docs/pedralva.png" alt="Castelo de Pedralva com muralha, torres de telhado azul, mercado e torre principal"></p>

| Quem | O que faz |
| --- | --- |
| Alden, o Negociante | Compra trigo, minério, madeira e couro |
| Brunna, a Espadeira | Vende as lâminas dos três reinos, arcos e escudos |
| Godric, o Armeiro | Vende armaduras nas cores de cada reino |
| Tomé, o Pescador | Vende varas e compra peixes |
| Mirela, a Taverneira | Vende comida e sidra |
| Rurik, o Caçador | Paga por restos de monstros |
| Ysolde, a Domadora | Vende tudo para domar e montar um dragão |

## Os três reinos

🔵 **Norvendal** · 🟡 **Solmar** · 🔴 **Brasmonte**

Quem chega recebe 20 coroas e escolhe um reino. A escolha é definitiva, rende mais 10 coroas, e pessoas do mesmo reino não se ferem.

## Moeda, peixes e lâminas

<p align="center"><img src="docs/itens.png" alt="Coroa, Carpa Real, Enguia da Bruma, Lúcio de Prata, Peixe-Dragão e as três lâminas dos reinos"></p>

O **Peixe-Dragão** é o mais raro do lago e vale 60 coroas.

## Trovaal, o dragão de tempestade

<p align="center"><img src="docs/poses.png" alt="Trovaal parado, voando e deitado"></p>

| Ação | Como fazer |
| --- | --- |
| Domar | Dar 10 bagas brilhantes |
| Montar | Colocar uma sela e clicar com a mão vazia |
| Subir e descer | Espaço e Alt esquerdo |
| Avançar | W, na direção em que você olha |
| Soltar raio | R, a cada 3 segundos |
| Deitar ou seguir | Clicar com um graveto |

*As imagens foram desenhadas fora do jogo, com os modelos, as texturas e as construções reais.*

## Evolução

- [x] Trovaal: domar, selar, montar, voar e soltar raio
- [x] Castelo, lojas, moeda, pesca e reinos
- [ ] Conferir o visual dentro do Minecraft
- [ ] Trovaal aparecendo sozinho no mundo
- [ ] Missões e chefes
- [ ] Castelos dos três reinos e disputa entre eles
- [ ] Ovos, filhotes e ninhos
- [ ] Mais dragões

## Compilar

Copie as pastas de `mods` para a pasta `mods` do código do moddedMC e rode `scripts\pack-mod.ps1 -Crate eldravar` e `-Crate trovaal`. A taverna usa itens do mod `farmersdelight`, que já vem no moddedMC. Para erguer a capital, use `/function eldravar:fundar` onde quer o centro do castelo. **O comando limpa uma área de 69 × 69 blocos.**

## Licença

[LGPL-3.0](LICENSE). Modelos, texturas, construções e código de Eldravar e do Trovaal são originais. O projeto não tem ligação com a Mojang nem com a Microsoft.
