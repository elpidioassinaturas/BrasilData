# Altura do dossel e do terreno (ICESat-2, NASA)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

Os segmentos de 100 m do laser do ICESat-2 (ATLAS, NASA), do produto ATL08 versão 7: em cada um, a altura do dossel (h_canopy, a altura em que ficam 98% dos fótons das copas acima do terreno) e a altitude do terreno (h_te_best_fit), com a abertura do dossel, a declividade, o feixe e a data. A janela escolhe qual das duas pinta os pontos.

![Mapa exemplo: Altura do dossel e do terreno (ICESat-2, NASA) em Manaus (AM)](icesat2.png)

*Mapa exemplo: Manaus (AM), feito com o plugin.*

| | |
|---|---|
| **Onde na aba** | Vegetação e meio ambiente › Vegetação |
| **Fonte** | NASA (NSIDC DAAC e Earthdata GIS) |
| **Período** | um ciclo de 91 dias da órbita: de 10/12/2025 a 12/03/2026 (o serviço beta do Earthdata GIS). |
| **Resolução ou escala** | pontos a cada 100 m ao longo das faixas do laser (3 pares de feixes, separados por uns 3 km), cerca de 13 m de diâmetro cada disparo. |
| **Unidades** | metros; a altitude do terreno sobre o elipsoide WGS84, que no Brasil difere da altitude dos mapas (sobre o geoide) em até umas três dezenas de metros, para mais ou para menos. |
| **Legenda** | A altura do dossel em 6 classes fixas, do bege (até 5 m) ao verde-escuro (mais de 30 m); a altitude do terreno em 6 quantis da área, do verde (mais baixo) ao marrom-escuro (mais alto). |
| **Cuidados de uso** | O laser mede só faixas estreitas, não a área inteira: entre as faixas não há dado, e um ciclo dá poucas passagens num município (em Viçosa, uma). Nuvens apagam trechos, e o campo layer_flag marca os prováveis com nuvem. Os feixes fracos (bm_strength = weak) e os disparos de dia (solar_elevation acima de 0) são mais ruidosos, e uma altura de dossel acima de 60 m quase sempre é ruído. A altitude do terreno não é a dos mapas: vem sobre o elipsoide. O serviço é beta e pode mudar de endereço. |
| **Licença** | política de dados da NASA: uso livre e gratuito, com a citação. |
| **Citação** | Neuenschwander, A. L. et al. 2025, ATLAS/ICESat-2 L3A Land and Vegetation Height (ATL08), versão 7, NSIDC DAAC, doi:10.5067/ATLAS/ATL08.007; pelo serviço beta 100 m Land Segment ATL08 do Earthdata GIS. |
| **App desktop** | sim |
| **App web** | sim, pelo cabeçalho de CORS do servidor (testado no app web em 14/12/2026, em Manaus); com mais de 2.000 segmentos, a camada vem em partes, e o mesmo clique as junta e recorta pela área quando todas chegam. |

[Todas as camadas](README.md)
