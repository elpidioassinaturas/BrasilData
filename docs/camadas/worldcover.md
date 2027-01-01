# Cobertura da terra a 10 m (ESA WorldCover ou Esri)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

A cobertura da terra a 10 m de um de dois mapas mundiais: o ESA WorldCover, onze classes feitas com imagens do Sentinel-1 e do Sentinel-2 por um consórcio liderado pela VITO, ou a cobertura anual da Esri, nove classes feitas com o Sentinel-2 por aprendizado profundo (Impact Observatory).

![Mapa exemplo: Cobertura da terra a 10 m (ESA WorldCover ou Esri) em Manaus (AM)](worldcover.png)

*Mapa exemplo: Manaus (AM), com o dado do plugin e a folha feita à parte no RustGIS.*

| | |
|---|---|
| **Onde na aba** | Vegetação e meio ambiente › Uso e cobertura. |
| **Fonte** | ESA WorldCover (ESA, consórcio liderado pela VITO) ou Esri e Impact Observatory, pelo Microsoft Planetary Computer. |
| **Período** | ESA: 2020 (versão 100 do algoritmo) ou 2021 (versão 200); Esri: um ano de 2017 a 2023. |
| **Resolução ou escala** | 1/12.000° (cerca de 10 m), posta na grade do projeto com a classe mais frequente; numa grade mais grossa, a visão reduzida do arquivo (a classe mais frequente). |
| **Unidades** | classe (valor do pixel, de 10 a 100) |
| **Legenda** | As cores oficiais: 10 árvores (verde-escuro), 20 arbustos (laranja), 30 campo e pastagem (amarelo), 40 cultivos anuais (rosa), 50 área construída (vermelho), 60 solo exposto ou vegetação esparsa (cinza), 80 água (azul), 90 área úmida herbácea (azul-esverdeado), 95 manguezal (verde-água). Na Esri: 1 água (azul), 2 árvores (verde), 4 vegetação alagada (lilás), 5 cultivos (laranja), 7 área construída (vermelho), 8 solo exposto (cinza), 10 nuvens (cinza-escuro), 11 campo e pastagem (bege). |
| **Cuidados de uso** | Os mapas de 2020 e 2021 usam versões diferentes do algoritmo: a diferença entre eles mistura mudança do terreno e de método, e não se subtrai um do outro. A acurácia geral publicada é de 74,4% (2020) e 76,7% (2021), no mundo. Pelo manual do produto, pastagem e campo nativo são a mesma classe (30, que pode ter lavoura não cultivada no ano); floresta nativa e plantada também (10); cultivos (40) são só os anuais, e lavouras perenes lenhosas, como o café e a laranja, entram em árvores ou arbustos. Para o uso da terra no Brasil ano a ano, com pastagem e silvicultura separadas, o MapBiomas. Até 24 blocos de 3° por clique. Quando o Planetary Computer não atende ou limita os pedidos, os mesmos arquivos da ESA vêm do balde dela na AWS. Na Esri, a acurácia publicada é de cerca de 75% no mundo; os anos são da mesma série, mas parte da mudança de um ano para outro é erro do modelo, e as nuvens ficam como classe. |
| **Licença** | CC BY 4.0 |
| **Citação** | © ESA WorldCover project 2020 ou 2021 / Contains modified Copernicus Sentinel data (2020 ou 2021) processed by ESA WorldCover consortium. Zanaga, D. et al. (2021), ESA WorldCover 10 m 2020 v100, doi:10.5281/zenodo.5571936; Zanaga, D. et al. (2022), ESA WorldCover 10 m 2021 v200, doi:10.5281/zenodo.7254221; ou Esri Land Cover (ano): produced by Impact Observatory for Esri, © 2024 Esri, CC BY 4.0 (Karra, K. et al. 2021, doi:10.1109/IGARSS47720.2021.9553499). |
| **App desktop** | sim |
| **App web** | não (a leitura da janela remota só existe no desktop e na linha de comando). |

[Todas as camadas](README.md)
