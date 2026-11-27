# Especificação 1: Scaffold e Inicialização do joaju-chem

- **ID do Ticket:** #1
- **Status:** Concluído (Fase 9)
- **Autora:** Lumen
- **Alinhamento:** GOST 1.1.0 (Rust)

## 1. Contexto & Escopo
Crate autônoma e autônoma `joaju-chem` para renderização de fórmulas e estruturas moleculares químicas em 2D SVG a partir de notação SMILES e blocos ````openchemlib`` e ````openbabel``.

## 2. Implementação
- Crate type `["rlib", "staticlib"]`
- CLI isolado sob feature `cli`
- Testes unitários com etanol e anel benzênico
- Publicado no registro `gambi` (`v0.1.0`)
