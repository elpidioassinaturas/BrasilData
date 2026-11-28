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
| **Resolução ou escala** | pontos: um horizonte de um perfil; 703 coordenadas vêm do trabalho de origem, 110 foram convertidas de UTM e 262 são o baricentro do município ou do estado (campo coord_origem). |
| **Unidades** | cm³/cm³ (água retida, água disponível, porosidade, θs e θr de van Genuchten), cm/dia (condutividade saturada), g/cm³ (densidade do solo), % (argila, silte e areia), 1/cm (α de van Genuchten). |
| **Legenda** | Pontos coloridos pela classe da propriedade escolhida no horizonte que contém a profundidade (5, 10, 30, 50 ou 100 cm), com o valor no campo de unidade no nome (agua_disp_cm3cm3, cc_cm3cm3, pm_cm3cm3, ksat_cm_dia, densidade_gcm3, porosidade_cm3cm3). Cada ponto traz também as outras propriedades, os parâmetros de van Genuchten (vg_theta_s, vg_theta_r, vg_alfa_1cm, vg_n), a textura, a classe do solo (SiBCS antiga e WRB), o município, o ano, a origem da coordenada e a referência do trabalho de origem. |
| **Cuidados de uso** | Poucos pontos e muito desiguais: RS 316 horizontes, SP 183, RJ 115, GO 98, SC 75, MG 63, AM 60, e o resto bem menos; em áreas pequenas, quase sempre não há nenhum. 262 horizontes estão no centro do município ou do estado (coord_origem), e não onde o perfil foi aberto. Os métodos de laboratório variam entre os trabalhos (campo WR_Method na planilha original). Alguns horizontes têm a água retida a 1.500 kPa maior que a 33 kPa (água disponível negativa). A classe do solo é a do trabalho de origem, em geral na nomenclatura antiga. A planilha não declara a licença: o plugin lê o arquivo do RIGEO sem redistribuí-lo, e o uso deve citar Ottoni et al. (2018). Os campos pessoais da planilha (nome, endereço e e-mail do responsável) ficam de fora. |
| **Licença** | não declarada (o RIGEO: todos os direitos reservados, salvo indicação); use com a citação. |
| **Citação** | Ottoni, M. V.; Ottoni Filho, T. B.; Schaap, M. G.; Lopes-Assad, M. L. R. C.; Rotunno Filho, O. C., Hydrophysical Database for Brazilian Soils (HYBRAS) and pedotransfer functions for water retention, Vadose Zone Journal 17:170095, 2018; dados no RIGEO do SGB (HYBRAS v1, 2020). |
| **App desktop** | sim |
| **App web** | ainda não testado: o RIGEO libera a leitura pelo navegador; precisa de um RustGIS depois da 0.8.0. |

[Todas as camadas](README.md)
