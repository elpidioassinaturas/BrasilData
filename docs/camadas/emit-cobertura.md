# Cobertura da superfície (EMIT)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

A cobertura fracionada da superfície do EMIT, o espectrômetro de imagem da NASA na Estação Espacial Internacional: em cada célula, a parte de solo exposto, de vegetação verde (fotossintética) e de vegetação seca e palha (não fotossintética), estimada do espectro de 285 bandas por mistura espectral (E(MC)², Ochoa et al., 2025); ou as três numa composição colorida.

![Mapa exemplo: Cobertura da superfície (EMIT) em Viçosa (MG)](emit-cobertura.png)

*Mapa exemplo: Viçosa (MG), feito com o plugin.*

| | |
|---|---|
| **Onde na aba** | Imagens de satélite › Hiperespectral |
| **Fonte** | NASA/JPL e LP DAAC |
| **Período** | uma passagem (as cenas de um dia), de agosto de 2022 em diante: a que cobre a área com menos nuvem, ou a do dia escolhido. |
| **Resolução ou escala** | 60 m (cenas de cerca de 75 km), posta na grade do projeto. |
| **Unidades** | % da célula (0 a 100); a incerteza, em pontos de %. |
| **Legenda** | Solo exposto em laranja e marrom; vegetação verde em verde; vegetação seca e palha em bege e marrom; mais escuro, mais da fração. Nas três em cores: vermelho é solo, verde é vegetação verde, azul é vegetação seca; branco e cinza, mistura. |
| **Cuidados de uso** | As três frações somam perto de 100% e saem de um modelo de mistura com uma biblioteca de espectros mundial: em solos escuros, sombras de relevo e cultivos jovens o erro cresce; confira com a incerteza. A máscara do EMIT tira nuvem, área construída, água e neve, mas deixa bordas de nuvem e sombras. Cada passagem é de um dia: o solo exposto depende da época (preparo, colheita, seca). A nuvem do catálogo é a da cena inteira. Pede o login Earthdata. |
| **Licença** | dados da NASA de uso livre e aberto, com citação. |
| **Citação** | EMIT L2B Fractional Cover and Uncertainty 60 m V002, doi:10.5067/EMIT/EMITL2BFRCOV.002, e V001, doi:10.5067/EMIT/EMITL2BFRCOV.001, NASA LP DAAC. |
| **App desktop** | sim |
| **App web** | No app web: depende do login Earthdata, que o RustGIS guarda no desktop; ainda não testado no web. |

[Todas as camadas](README.md)
