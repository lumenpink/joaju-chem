# Spec 13: Padronizar identificador único `chem` sem aliases

## 1. Contexto e Problema
Em `src/lib.rs`, `render_chem` detectava blocos cercados com `openchemlib` ou `openbabel` e assumia `"openchemlib"` como formato padrão. A multiplicidade de aliases (`chem`, `openchemlib`, `openbabel`, `smiles`, `quimica`) entre os clientes do ecossistema gerava confusão sobre qual rótulo usar.

## 2. Árvore de Decisões (Natasha)
- **Alternativa A (Descartada):** Manter `openchemlib` e `openbabel` como aliases ao lado de `chem`.
  - *Por que descartada:* Múltiplos nomes para o mesmo motor criam ambiguidade desnecessária em fase pré-1.0.
- **Alternativa B (Escolhida):** Travar `chem` como identificador único em `render_chem` (regex ` ```chem ` e formato padrão `"chem"`).

## 3. Critérios de Aceite
1. Blocos ` ```chem\n...\n``` ` são reconhecidos e retornam formato `"chem"`.
2. Strings SMILES puras com `forced_format = None` retornam formato `"chem"`.
3. Aliases legados (`openchemlib`, `openbabel`) não são mais reconhecidos como cerca de bloco químico.
