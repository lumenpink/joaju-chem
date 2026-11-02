# Spec 11: Integrar Notificação de Cascata ao Kombinat no ci.yml

## 1. Contexto e Motivação
Com a implementação do Kombinat como daemon central de orquestração de builds e propagação de versões SemVer no ecossistema Joaju, a esteira CI do `joaju-chem` deve notificar o Kombinat via HTTP (`POST http://127.0.0.1:4040/api/cascade/dispatch`) imediatamente após publicar com sucesso a crate no registry Gambi e os binários em Generic Packages.

Além disso, removemos quaisquer termos contrários às diretrizes de estilo do repositório.

## 2. Requisitos Técnicos
- Adicionar step de notificação ao daemon Kombinat no job `publish` de `.forgejo/workflows/ci.yml`.
- O payload deve ser JSON contendo `package: "joaju-chem"` e `version: "${VERSION}"`.
- Atualizar a suíte de testes `tests/ci_pipeline_spec.rs` para auditar a existência da notificação ao Kombinat no workflow.

## 3. Plano de Testes (DD-TDD)
- Fase 4 (Red Test): Adicionado teste em `tests/ci_pipeline_spec.rs` verificando presença de `http://127.0.0.1:4040/api/cascade/dispatch` e `joaju-chem`.
- Fase 5 (Green Implement): Atualizado `.forgejo/workflows/ci.yml` com novo step de notificação ao Kombinat e purga de termos não autorizados.
- Fase 8: Testes verdes, clippy limpo, `cccp check --strict` com 100% de conformidade.

## 4. Status do Ciclo DD-TDD
- **Status:** Concluído com sucesso (Fases 1 a 9).
