# Especificação Técnica — Ticket #6
## Idempotência Estrita em Cargo Publish no Pipeline de CI

**Norma de Referência:** GOST v1.5.0 (Perfil Lumen — Seção 9)  
**Status:** Aprovado para Implementação  
**Data:** 2026-10-27  

---

### 1. Escopo e Objetivos

Esta especificação formaliza o tratamento estrito de erros de publicação para a crate `joaju-chem` no registry soberano Forgejo (`gambi`):

1. **Falha Estrita em Erros Reais:** Qualquer erro de autenticação (HTTP 401/403), rede, compilação de pacote ou token inválido DEVE resultar em término com código de saída diferente de zero (`exit $STATUS`), falhando a esteira de CI imediatamente sem mascaramento.
2. **Idempotência para Versões Já Publicadas:** Como o registro de pacotes Cargo do Forgejo é imutável, o upload da mesma versão (`joaju-chem@<versao>`) é rejeitado pelo Cargo (`already exists on gambi index`). Caso a falha decorra unicamente do fato de a versão já constar no índice, o workflow deve registrar uma nota informativa no log do runner e concluir o passo de publicação com sucesso, prosseguindo para as etapas subsequentes.
3. **Preservação do Upload de Generic Packages:** A publicação do binário estático `libjoaju_chem.a` em Generic Packages permanece estrita via `curl -s -f --http1.1 --retry 3`, abortando em caso de erro.
