# Especificação 4: Estabilizar Upload de Staticlib no CI

- **ID do Ticket:** #4
- **Status:** Concluído (DD-TDD) (closes #4)
- **Autora:** Lumen
- **Alinhamento:** GOST 1.1.0 (Rust)

## 1. Contexto & Motivação
A esteira de publicação do `joaju-chem` falhou com `exitcode 18` (`CURLE_PARTIAL_FILE`) ao fazer upload do binário estático de 56MB para o Forgejo Generic Packages. Isso ocorre quando transferências HTTP/2 sofrem interrupção ou reset de stream durante o streaming de arquivos grandes pelo proxy.
Para estabilizar o envio de arquivos de grande porte, as chamadas `curl -T` devem utilizar HTTP/1.1 (`--http1.1`), falhar em código HTTP não-2xx (`-f`), e tentar retransmissão automática (`--retry 3`).

## 2. Requisitos Técnicos
1. Modificar `.forgejo/workflows/ci.yaml` para incluir as flags:
   `curl -s -f --http1.1 --retry 3 -X PUT ...`
2. Atualizar teste em `tests/ci_pipeline_spec.rs` para assegurar que `--http1.1` esteja presente.

## 3. Critérios de Aceitação
1. `tests/ci_pipeline_spec.rs` validando flags de estabilidade HTTP.
2. `cargo fmt --check` e `cargo clippy --all-targets -- -D warnings` sem avisos.
3. `cccp check --strict` 100% conforme.

## 4. Registro de Fases do DD-TDD
- [x] Fase 1 (Ticket): #4
- [x] Fase 2 (Branch): `fix/4-estabilizar-upload-staticlib-ci`
- [x] Fase 3 (Spec): Especificação técnica elaborada
- [x] Fase 4 (Red Test): Validação da ausência das flags no teste (`tests/ci_pipeline_spec.rs`)
- [x] Fase 5 (Green Implement): Adição de `--http1.1 --retry 3 -f`
- [x] Fase 6 (Refactor): Limpeza e documentação
- [x] Fase 7 (Mutation Test): Validação de erros em curl
- [x] Fase 8 (Quality Gate): Conformidade Gosplan e testes verdes
- [x] Fase 9 (Finish & Close): Concluído (closes #4)
