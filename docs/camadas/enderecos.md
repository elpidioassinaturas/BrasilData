# Endereços (CNEFE 2022) e lugares (Overture)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

Um ponto por endereço do Censo 2022 (o Cadastro Nacional de Endereços para Fins Estatísticos do IBGE), com a rua, o número e o CEP: 89,9 milhões no país. Ou, na opção Lugares, os pontos de interesse do Overture Maps (comércio, serviços, saúde, escolas, igrejas...), pela categoria.

![Mapa exemplo: Endereços (CNEFE 2022) e lugares (Overture) em Viçosa (MG)](enderecos.png)

*Mapa exemplo: Viçosa (MG), com o dado do plugin e a folha feita à parte no RustGIS.*

| | |
|---|---|
| **Onde na aba** | Território › Edificações |
| **Fonte** | IBGE (CNEFE do Censo 2022), pelo Overture Maps Foundation; lugares: Overture Maps Foundation (Meta, Microsoft, Foursquare e outros). |
| **Período** | Censo Demográfico 2022, na versão mais recente do tema de endereços do Overture Maps (as versões saem todo mês); os lugares, na mesma versão do Overture. |
| **Resolução ou escala** | um ponto por endereço (coordenada do CNEFE). |
| **Unidades** | sem unidade (pontos) |
| **Legenda** | Duas cores: endereço com número (vermelho) e sem número (cinza). O número é o rótulo de 1:3.000 para perto. Os lugares: uma cor por grupo da categoria (alimentação, comércio, serviços, saúde, educação, governo, religião e cultura, esporte, hospedagem e transporte, natureza, outros). |
| **Cuidados de uso** | Só aparece de 1:50.000 para perto. Com uma área, vêm só os pontos dela, recortados pelo contorno; sem área, ou numa grande demais para o RustGIS ler só ela, a camada é lida no lugar, mostra o que a vista mostra (até 60 mil pontos) e não pode ser exportada. Um ponto por coordenada: os apartamentos de um prédio contam uma vez. O município e o bairro não vêm (o RustGIS deixa de fora as listas do Overture). A qualidade da coordenada varia, sobretudo no campo. O dado não tem moradores nem o uso do imóvel. Os lugares vêm de fontes como a Meta e a Foursquare: há lugares fechados, repetidos ou mal posicionados (os de confiança abaixo de 0,5 ficam sem símbolo); o nome vem no campo names.primary quando a camada é recortada, e o endereço não vem. |
| **Licença** | dados abertos do IBGE, com citação da fonte (a página de atribuição do Overture diz CC0); lugares: CDLA Permissive 2.0. |
| **Citação** | IBGE, Censo Demográfico 2022, Cadastro Nacional de Endereços para Fins Estatísticos (CNEFE), processado pelo AddressForAll e pelo OpenAddresses; tema de endereços do Overture Maps Foundation; Overture Maps Foundation, tema de lugares (places). |
| **App desktop** | sim |
| **App web** | ainda não testado no web (o bucket do Overture libera a leitura pelo navegador); precisa de um RustGIS que leia GeoParquet no lugar (0.7.0). |

[Todas as camadas](README.md)
