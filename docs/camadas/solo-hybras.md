# Propriedades hídricas do solo (HYBRAS)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

Os horizontes de solo do HYBRAS (Hydrophysical Database for Brazilian Soils), a base hidrofísica dos solos do Brasil organizada por Ottoni et al. (2018) e publicada pelo Serviço Geológico do Brasil: a água retida a 33 kPa (capacidade de campo) e a 1.500 kPa (ponto de murcha), a água disponível, a condutividade hidráulica saturada, a densidade, a porosidade, a textura e os parâmetros de van Genuchten de 1.075 horizontes de 445 perfis, reunidos de trabalhos publicados.

![Mapa exemplo: Propriedades hídricas do solo (HYBRAS) em Brasil](solo-hybras.png)

*Mapa exemplo: Brasil, com o dado do plugin e a folha feita à parte no RustGIS.*

| | |
|---|---|
| **Onde na aba** | Meio físico › Solos |
| **Fonte** | Serviço Geológico do Brasil (SGB), RIGEO |
| **Período** | trabalhos de origem de várias décadas (campo year); versão 1 da base, de 2020. |
| **Resolução ou escala** | pontos: um horizonte de um perfil. O arquivo todo tem só 110 coordenadas distintas: muitos perfis de um estudo dividem a coordenada do estudo (o campo lugar junta os da mesma coordenada). Dos 1.075 horizontes, 703 têm a coordenada do trabalho de origem, 110 a convertida de UTM e 262 a do baricentro do município ou do estado (campo coord_origem). |
| **Unidades** | cm³/cm³ (água retida, água disponível, porosidade, θs e θr de van Genuchten), cm/dia (condutividade saturada), g/cm³ (densidade do solo), % (argila, silte e areia), 1/cm (α de van Genuchten). |
| **Legenda** | Pontos coloridos pela classe da propriedade escolhida no horizonte que contém a profundidade (5, 10, 30, 50 ou 100 cm), com o valor no campo de unidade no nome (agua_disp_cm3cm3, cc_cm3cm3, pm_cm3cm3, ksat_cm_dia, densidade_gcm3, porosidade_cm3cm3). Cada ponto traz também as outras propriedades, os parâmetros de van Genuchten (vg_theta_s, vg_theta_r, vg_alfa_1cm, vg_n), a textura, a classe do solo (SiBCS antiga e WRB), o município, o ano, a origem da coordenada (coord_origem), o lugar (lugar), a tensão da capacidade de campo (cc_tensao_kpa, 33 ou 30 kPa), a marca dos parâmetros de van Genuchten no limite do ajuste (vg_no_limite) e a referência do trabalho de origem. |
| **Cuidados de uso** | Poucos pontos e muito desiguais: RS 316 horizontes, SP 183, RJ 115, GO 98, SC 75, MG 63, AM 60, e o resto bem menos; em áreas pequenas, quase sempre não há nenhum. Os pontos se empilham: muitos perfis de um estudo dividem a coordenada do estudo, e a 10 cm os 420 horizontes do Brasil caem em só 89 lugares (199 perfis num ponto só, em Capão do Leão, RS); o aviso conta os lugares. 262 horizontes estão no centro do município ou do estado (coord_origem), e não onde o perfil foi aberto. 156 horizontes (70 de SP) não têm a água retida a 33 kPa: a capacidade de campo e a água disponível usam então a de 30 kPa (campo cc_tensao_kpa). A Ksat zero (6 horizontes do PA) é tratada como falta. Os parâmetros de van Genuchten vêm do ajuste do HYBRAS, com α em 1/cm: 89 horizontes têm α = 0,99999 e 7 têm n = 15, os limites do ajuste (vg_no_limite = sim); a curva passa pelos pontos medidos, mas esses parâmetros não têm sentido físico. Os métodos de laboratório variam entre os trabalhos (campo WR_Method na planilha original). Alguns horizontes têm a água retida a 1.500 kPa maior que a 33 kPa (água disponível negativa). A classe do solo é a do trabalho de origem, em geral na nomenclatura antiga. A planilha não declara a licença: o plugin lê o arquivo do RIGEO sem redistribuí-lo, e o uso deve citar Ottoni et al. (2018). Os campos pessoais da planilha (nome, endereço e e-mail do responsável) ficam de fora. |
| **Licença** | não declarada (o RIGEO: todos os direitos reservados, salvo indicação); use com a citação. |
| **Citação** | Ottoni, M. V.; Ottoni Filho, T. B.; Schaap, M. G.; Lopes-Assad, M. L. R. C.; Rotunno Filho, O. C., Hydrophysical Database for Brazilian Soils (HYBRAS) and pedotransfer functions for water retention, Vadose Zone Journal 17:170095, 2018, doi:10.2136/vzj2017.05.0095; dados no RIGEO do SGB (HYBRAS v1, 2020). |
| **App desktop** | sim |
| **App web** | ainda não testado: o RIGEO libera a leitura pelo navegador; precisa de um RustGIS depois da 0.8.0. |

[Todas as camadas](README.md)
