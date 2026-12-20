# Gestão e qualidade da água (ANA)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

A camada de gestão ou qualidade da água escolhida na janela do comando, dos serviços do SNIRH (ANA): o enquadramento dos rios federais em classes de qualidade; os trechos com marco regulatório ou alocação negociada de água; os comitês de bacia estaduais e interestaduais; as estações da Rede Nacional de Monitoramento da Qualidade da Água (RNQA); o IQA médio do último ano de cada ponto; as estações de tratamento de esgoto do Atlas Esgotos; as barragens do SNISB, com o uso, a categoria de risco e o dano potencial; os municípios com seca em 2015; o Índice de Segurança Hídrica 2035 por ottobacia; e os poços de monitoramento das águas subterrâneas (RIMAS).

*O mapa exemplo, de Minas Gerais, ainda não foi gerado: rode `scripts/mapas_exemplo.py ana-gestao`.*

| | |
|---|---|
| **Onde na aba** | Água › Recursos hídricos |
| **Fonte** | ANA |
| **Período** | a de cada camada: comitês 2021, RNQA e RIMAS 2020, ETEs 2020, IQA do último ano de cada ponto (até 2021), seca 2015, ISH cenário 2035; enquadramento, alocação e SNISB, a versão atual do serviço. |
| **Resolução ou escala** | trechos da BHO (enquadramento, alocação), ottobacias (ISH), limites das bacias e dos municípios, e pontos (estações, ETEs, barragens, poços). |
| **Unidades** | classe 1 a 4 (enquadramento, CONAMA 357/2005); IQA de 0 a 100; altura em m e volume em hm³ (barragens); ISH de 1 a 5; nível d'água em m (RIMAS). |
| **Legenda** | Enquadramento: a classe de cada trecho (CLASSE). IQA: até 19 péssima, 20–36 ruim, 37–51 regular, 52–79 boa, 80–100 ótima (MEDIQA). Barragens: o dano potencial associado (DANO_POTENCIAL). ISH: o grau de segurança hídrica, de mínimo a máximo (ISH_BRA_GR). |
| **Cuidados de uso** | O enquadramento é a meta de qualidade, não a qualidade medida, e só cobre os rios federais enquadrados. O cadastro do SNISB é declarado e tem campos vazios; o nome do empreendedor fica de fora. O ISH tem centenas de milhares de ottobacias: em áreas grandes, a camada é pesada, e o plugin recusa a área acima do limite medido para cada camada. Os comitês vêm inteiros, sem recorte. Os municípios com seca em 2015 vêm só no desktop: o servidor recusa o app web. |
| **Licença** | dados abertos; licença não declarada no serviço. |
| **Citação** | ANA, SNIRH: Enquadramento dos Corpos d'Água; Marcos Regulatórios e Processos de Alocação de Água; Comitês de Bacias Hidrográficas (2021); RNQA; Indicadores de Qualidade da Água; Atlas Esgotos (ETE 2020); SNISB; Vulnerabilidade a Inundações; Municípios Atingidos por Eventos de Seca em 2015; Índice de Segurança Hídrica; RIMAS. |
| **App desktop** | sim |
| **App web** | sim |

[Todas as camadas](README.md)
