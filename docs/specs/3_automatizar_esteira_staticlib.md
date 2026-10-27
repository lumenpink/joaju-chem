# Especificação 3: Automatizar Esteira de Pacotes Estáticos no CI

- **ID do Ticket:** #3
- **Status:** Concluído (DD-TDD) (closes #3)
- **Autora:** Lumen
- **Alinhamento:** GOST 1.1.0 (Rust)

## 1. Contexto & Motivação
A crate `joaju-chem` exporta símbolos FFI em `staticlib` (`libjoaju_chem.a`). Para dispensar compilações manuais ou uploads pontuais, o pipeline de CI do Forgejo deve compilar o alvo estático em release e publicá-lo automaticamente no registro de pacotes genéricos do Forgejo (`https://gambi.2lp.in/api/packages/lumen/generic/joaju-chem-static/...`) a cada push na branch `main` ou tag.

## 2. Requisitos Técnicos
1. Adicionar job `publish-and-deploy` em `.forgejo/workflows/ci.yaml`:
   - Executa no container `gambi.2lp.in/lumen/gost-ci-cross:latest`.
   - Compila release `cargo build --release`.
   - Extrai a versão canônica e faz upload via `curl -X PUT` com `FORGEJO_TOKEN`.
   - Também publica a crate Cargo no registry soberano `gambi` (`cargo publish --registry gambi --allow-dirty`).

## 3. Critérios de Aceitação
1. Workflow válido e verificado por teste em `tests/ci_pipeline_spec.rs`.
2. `cccp check --strict` 100% conforme.

## 4. Registro de Fases do DD-TDD
- [x] Fase 1 (Ticket): #3
- [x] Fase 2 (Branch): `chore/3-automatizar-esteira-staticlib`
- [x] Fase 3 (Spec): Especificação técnica elaborada
- [x] Fase 4 (Red Test): Validação da presença do pipeline em teste dedicado
- [x] Fase 5 (Green Implement): Implementação do workflow em `.forgejo/workflows/ci.yaml`
- [x] Fase 6 (Refactor): Documentação dos pacotes genéricos no README
- [x] Fase 7 (Mutation Test): Validação de caminhos de execução
- [x] Fase 8 (Quality Gate): Conformidade Gosplan
- [x] Fase 9 (Finish & Close): Concluído (closes #3)
