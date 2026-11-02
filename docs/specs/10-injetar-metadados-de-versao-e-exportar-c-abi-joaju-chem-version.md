# Spec 10: Injetar Metadados de Versão e Exportar C-ABI joaju_chem_version

## 1. Contexto e Motivação
Para eliminar o acoplamento frágil com tags mutáveis como `latest` e viabilizar auditoria rigorosa de dependências em tempo de execução pelo binário integrador `joaju` e pelo orquestrador `kombinat`, a crate `joaju-chem` deve expor:
1. Uma constante Rust pública `pub const VERSION: &str` com a versão SemVer canônica.
2. Uma função C-ABI `#[no_mangle] pub extern "C" fn joaju_chem_version() -> *const c_char` retornando uma string terminada em null (`\0`).

## 2. Requisitos Técnicos
- `VERSION` reflete a versão declarada em tempo de compilação da crate (`env!("CARGO_PKG_VERSION")`).
- `joaju_chem_version()` possui linkage C estável (`#[no_mangle]`, `extern "C"`), retornando ponteiro estático imutável terminado em nulo, com zero alocações na heap.
- Testes de integração cobrem a constante e a chamada C-ABI via FFI.

## 3. Plano de Testes (DD-TDD)
- Criado teste de integração `tests/version_spec.rs`:
  - `test_rust_version_constant`: Valida que `joaju_chem::VERSION` não é vazio e segue formato SemVer.
  - `test_c_abi_version_export`: Invoca `joaju_chem_version()`, converte de ponteiro C para string Rust e assegura paridade total com `joaju_chem::VERSION`.

## 4. Conformidade Gosplan / GOST
- Formatação e linting estrito com `cargo clippy` (0 warnings).
- 100% dos testes passando (`cargo test`).
- 100% Gosplan compliance via `cccp check --strict`.

## 5. Status do Ciclo DD-TDD
- **Status:** Concluído com sucesso (Fases 1 a 9).
