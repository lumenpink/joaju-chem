# Spec 10: Injetar Metadados de Versão e Exportar C-ABI joaju_chem_version

## 1. Contexto e Motivação
Para eliminar o acoplamento frágil com tags mutáveis como `latest` e viabilizar auditoria rigorosa de dependências em tempo de execução pelo binário integrador `joaju` e pelo orquestrador `kombinat`, a crate `joaju-chem` deve expor:
1. Uma constante Rust pública `pub const VERSION: &str` com a versão SemVer canônica.
2. Uma função C-ABI `#[no_mangle] pub extern "C" fn joaju_chem_version() -> *const c_char` retornando uma string terminada em null (`\0`).

## 2. Requisitos Técnicos
- `VERSION` deve refletir a versão declarada em tempo de compilação da crate.
- `joaju_chem_version()` deve ter linkage C estável (`#[no_mangle]`, `extern "C"`), retornando ponteiro estático imutável terminado em nulo, sem alocação dinâmica em heap.
- Adicionar testes de integração cobrindo a constante e a chamada C-ABI via `unsafe`.

## 3. Plano de Testes (DD-TDD)
- Criar teste de integração `tests/version_spec.rs`:
  - Verificar se `joaju_chem::VERSION` não é vazio e bate com o SemVer válido.
  - Chamar `joaju_chem_version()` via C-ABI e converter o ponteiro para `&str`, garantindo igualdade a `joaju_chem::VERSION`.

## 4. Conformidade Gosplan / GOST
- Formatação e linting estrito com `cargo clippy`.
- 100% dos testes passando.
