# Spec Delta

## ADDED Requirements

### Requirement: Abertura rápida e instalador leve
O aplicativo MUST mostrar a tela inicial em menos de 2 segundos após ser aberto em um computador comum, e o instalador MUST ter menos de 20 MB.

#### Scenario: Medição de abertura
- **WHEN** o build de release é aberto e o tempo até a tela de Pesquisa ficar visível é medido em 5 execuções
- **THEN** a mediana das medições é menor que 2 segundos

#### Scenario: Medição do instalador
- **WHEN** o instalador é gerado pelo build de release
- **THEN** o arquivo do instalador tem menos de 20 MB
