# Proposal

## Why

Fase 4 de 4 do projeto "Parecer" (documento de origem: `openspec/Documentação Assistente de Pesquisa de Investimentos.md`). O app está funcional ao fim da fase 3. Antes da primeira versão, é preciso confirmar com medições que ele abre rápido e gera um instalador leve, e revisar segurança, termos de uso das fontes e avisos legais.

## What Changes

- Gerar o build de release e o instalador `.deb`.
- Medir o tamanho do instalador, o tempo de abertura e a resposta da interface durante uma consulta, e registrar os números em `docs/medicoes.md`.
- Revisar que a interface não faz rede, que nenhuma chave vai para disco ou log e que o aviso legal aparece em toda análise, com o resultado em `docs/revisao-seguranca.md`.
- Revisar os termos de uso da Tavily, com o resultado em `docs/fontes.md`.
- Completar o `README.md` com chave da Tavily, limites do plano gratuito, configuração da IA, uso de PDFs e aviso de que o app não é recomendação de investimento.

Fora do escopo desta fase: funções novas, builds para Windows e macOS e atualização automática.

**Entrega ao fim da fase:** instalador `.deb` gerado, medições e revisões registradas em `docs/`, README completo.

## Capabilities

### New Capabilities

Nenhuma.

### Modified Capabilities

- `app-shell`: acrescenta as metas medidas de tempo de abertura e de tamanho do instalador.

## Impact

- **Pré-requisito**: fases 1, 2 e 3 implementadas.
- **Código**: um comando `app_ready` e um registro de tempo no núcleo, para medir a abertura. Nenhuma outra mudança de comportamento.
- **Documentos novos**: `docs/medicoes.md`, `docs/revisao-seguranca.md`, `docs/fontes.md`.
- **Possível ajuste**: se os termos de uso da Tavily não permitirem o uso feito pelo app, a fase para e o usuário decide o que mudar.
