# Spec: Ticket #8 - Alinhar ao Perfil Lilya e ci.yml

## 1. Contexto e Motivação
Alinhamento do repositório `joaju-chem` às diretrizes GOST v2.0 com perfil `lilya` (`https://lilya.2lp.in/profile.md`), adoção da extensão canônica `.forgejo/workflows/ci.yml` e higienização de terminologia obsoleta.

## 2. Requisitos Técnicos
- Renomeação de `.forgejo/workflows/ci.yaml` para `.forgejo/workflows/ci.yml`.
- Atualização do teste `tests/ci_pipeline_spec.rs` para verificar `ci.yml`.
- Higienização de termos obsoletos no workflow de publicação.
- Conformidade estrita com `cccp check --strict`.

## 3. Critérios de Aceitação
- Testes de pipeline e compilação de fórmulas químicas 100% aprovados.
- 100% de conformidade com `cccp check --strict`.


## 4. Conclusão da Fase 9
- Workflow renomeado para `.forgejo/workflows/ci.yml`.
- Teste `tests/ci_pipeline_spec.rs` 100% verde.
- Perfil GOST alinhado para Lilya e vocabulário higienizado.
