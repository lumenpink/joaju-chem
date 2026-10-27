# Especificação 2: Habilitar C-ABI FFI e Esteira de Pacotes Estáticos

- **ID do Ticket:** #2
- **Status:** Concluído (DD-TDD) (closes #2)
- **Autora:** Lumen
- **Alinhamento:** GOST 1.1.0 (Rust)

## 1. Contexto & Motivação
A crate `joaju-chem` renderiza estruturas moleculares e notação SMILES gerando diagramas SVG em 2D. Para permitir que compiladores e aplicações clientes (como `joaju` e `mandu`) reutilizem binários pré-compilados sem compilar toda a árvore de dependências de química (`chematic-smiles`, `chematic-depict`, `chematic-core`, etc.), a `staticlib` (`libjoaju_chem.a` e `joaju_chem.lib`) necessita de uma interface C-ABI pública estável.

Adicionalmente, a esteira de CI do Forgejo compila os alvos estáticos e publica no registro de pacotes genéricos soberano (`https://gambi.2lp.in/api/packages/lumen/generic/joaju-chem-static/...`).

## 2. Requisitos Técnicos
1. **Interface C-ABI (FFI):**
   - Função `joaju_chem_render`:
     ```c
     int32_t joaju_chem_render(
         const char* raw_code,
         const char* forced_format,
         char** out_format,
         char** out_svg,
         char** out_error
     );
     ```
     Retorna `0` em sucesso (alocando strings em `out_format` e `out_svg`) e `-1` em falha (alocando mensagem em `out_error`).
   - Função `joaju_chem_free_string(char* ptr)` para liberar ponteiros de string retornados pela FFI.

2. **Garantia de Compilação `staticlib`:**
   - [Cargo.toml](file:///home/lumen/src/joaju-chem/Cargo.toml) define `crate-type = ["rlib", "staticlib"]`.
   - Teste unitário e de integração para FFI em `tests/ffi_spec.rs`.

3. **Automação de CI & Publicação Soberana:**
   - Adicionar workflow job no `.forgejo/workflows/ci.yaml` que compila `staticlib` em release e disponibiliza para consumo.

## 3. Critérios de Aceitação
1. Funções C-ABI exportadas e testadas via FFI binding em `tests/ffi_spec.rs`.
2. `libjoaju_chem.a` gerado e inspecionado (símbolo `joaju_chem_render` e `joaju_chem_free_string` presentes).
3. `cargo fmt --check` e `cargo clippy --all-targets -- -D warnings` sem avisos.
4. `cccp check --strict` 100% conforme.

## 4. Registro de Fases do DD-TDD
- [x] Fase 1 (Ticket): #2
- [x] Fase 2 (Branch): `feat/2-habilitar-c-abi-staticlib`
- [x] Fase 3 (Spec): Especificação técnica elaborada
- [x] Fase 4 (Red Test): Criar teste red para símbolos C-ABI (`tests/ffi_spec.rs`)
- [x] Fase 5 (Green Implement): Implementar módulo FFI (`src/ffi.rs`)
- [x] Fase 6 (Refactor): Limpeza de memória e testes para ponteiros nulos
- [x] Fase 7 (Mutation Test): Validação de mutação e resiliência em erros
- [x] Fase 8 (Quality Gate): fmt, clippy sem avisos e testes verdes (100% Gosplan)
- [x] Fase 9 (Finish & Close): Concluído (closes #2)
